//! Clocks of different places.
use crate::count::{hours, quantity, rule};
use crate::day::*;
use crate::zone::{self, ahead, length, letters, place, sourced, Moment, Place};
use quod_area::draw::Picture;
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

fn done(e: Expr) -> R {
    Ok(Out::Done(e))
}
/// What a clock shows is a moment, except in the two nights in which clocks are changed.
pub fn moment_of(cx: &mut Cx, p: &Place, local: i64) -> R<i64> {
    match p.moment(local) {
        Moment::Once(t) => Ok(t),
        Moment::Never(t) => cx.refuse(No::Undefined, say!("The clocks in {p} never show {t} on this day: they are put forward from {a} to {b}", p = p.name, t = said(local.rem_euclid(DAY)), a = said((t + p.kind(t - 1).ahead).rem_euclid(DAY)), b = said(p.local(t).rem_euclid(DAY)))),
        Moment::Twice(a, b) => {
            cx.note(say!("The clocks in {p} show {t} twice in this night. This is for the first time, in {x}; the second time, in {y}, is {d} later", p = p.name, t = said(local.rem_euclid(DAY)), x = letters(p.kind(a)), y = letters(p.kind(b)), d = length(b - a)));
            Ok(a)
        }
    }
}
/// Which zone was taken, for a name that somebody typed.
fn zone_note(cx: &mut Cx, p: &Place, t: i64) {
    match p.zone {
        "" => cx.note(say!("{p} is {u} all year", p = p.name, u = ahead(p.kind(t).ahead))),
        z if z == p.name => cx.note(say!("The time of {z} is {k} on this day", z, k = letters(p.kind(t)))),
        z => cx.note(say!("{p} keeps the time of {z}, on this day {k}", p = p.name, z, k = letters(p.kind(t)))),
    }
}
pub fn convert(cx: &mut Cx, a: &[Expr]) -> R {
    let (from, to, n) = (place(cx, &a[1])?, place(cx, &a[2])?, get(&a[3]).0);
    sourced(cx, date(n)[0])?;
    let t = moment_of(cx, &from, n * DAY + clock(&a[0]))?;
    zone_note(cx, &from, t);
    zone_note(cx, &to, t);
    done(moment(to.local(t)))
}
/// A moment with its time zone on the clocks of another place.
pub fn convert_moment(cx: &mut Cx, a: &[Expr]) -> R {
    let to = place(cx, &a[1])?;
    let Some(t) = crate::format::universal(cx, &a[0])? else {
        return cx.refuse(No::Input, "Say on which clocks this time is: DateObject[{2026, 12, 24, 15, 0, 0}, TimeZone -> \"Europe/Paris\"]");
    };
    let z = Expr::str(zone(&a[0]).unwrap_or(""));
    let from = place(cx, &z)?;
    zone_note(cx, &from, t);
    zone_note(cx, &to, t);
    done(moment(to.local(t)))
}
/// For a month and no day: the time there, if it is the same on all its days.
pub fn convert_month(cx: &mut Cx, a: &[Expr]) -> R {
    let (from, to, m) = (place(cx, &a[1])?, place(cx, &a[2])?, a[3].as_i64().filter(|m| (1..=12).contains(m)));
    let Some(m) = m else { return cx.refuse(No::Input, "A month is a number from 1 to 12") };
    // The next such month from today on, or that of the year that is named
    let y = match &a[4] {
        e if e.as_i64().is_some() => year(cx, e)?,
        e => { let [y, now, _] = date(get(e).0); y + (m < now) as i64 }
    };
    sourced(cx, y)?;
    cx.spend(100_000)?;
    let mut all: Vec<(i64, i64, i64)> = vec![];
    for n in number(y, m, 1)..number(y, m, 1) + days(y, m) {
        let local = n * DAY + clock(&a[0]);
        let t = match from.moment(local) { Moment::Once(t) | Moment::Twice(t, _) | Moment::Never(t) => t };
        let there = to.local(t) - n * DAY;
        if all.iter().all(|x| x.1 != there) {
            all.push((n, there, t));
        }
    }
    if let [_, (n, later, _), ..] = all[..] {
        return cx.refuse(No::Input, say!("In {m} {y} it depends on the day, because clocks are changed: first it is {a}, and from {d} on {b}. Write the day", m = MONTHS[m as usize - 1], y, a = said(all[0].1.rem_euclid(DAY)), d = day(n), b = said(later.rem_euclid(DAY))));
    }
    let (_, there, t) = all[0];
    zone_note(cx, &from, t);
    zone_note(cx, &to, t);
    cx.note(say!("On every day of {m} {y}", m = MONTHS[m as usize - 1], y));
    match there.div_euclid(DAY) { 1 => cx.note("That is on the next day"), -1 => cx.note("That is on the day before"), _ => {} }
    done(time(there))
}
pub fn summer_time(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, n) = (place(cx, &a[0])?, get(&a[1]).0);
    sourced(cx, date(n)[0])?;
    let t = noon(&p, n);
    let on = p.kind(t).ahead > p.changes(date(n)[0]).iter().flat_map(|c| [c.1.ahead, c.2.ahead]).min().unwrap_or(i64::MAX);
    zone_note(cx, &p, t);
    if p.changes(date(n)[0]).is_empty() {
        cx.note(say!("The clocks are not changed there in {y}", y = date(n)[0]));
    }
    done(Expr::bool(on))
}
pub fn local_time(cx: &mut Cx, a: &[Expr]) -> R {
    let p = place(cx, &a[0])?;
    let (n, Some(s)) = get(&a[1]) else { return cx.refuse(No::Input, "Say at which time, in universal time: DateObject[{2026, 12, 24, 15, 0, 0}]") };
    sourced(cx, date(n)[0])?;
    let t = n * DAY + s;
    zone_note(cx, &p, t);
    done(moment(p.local(t)))
}
/// Noon of a day at the place: far from every change.
fn noon(p: &Place, n: i64) -> i64 {
    let local = n * DAY + DAY / 2;
    match p.moment(local) { Moment::Once(t) | Moment::Never(t) | Moment::Twice(t, _) => t }
}
pub fn zone_of(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, n) = (place(cx, &a[0])?, get(&a[1]).0);
    let y = date(n)[0];
    sourced(cx, y)?;
    let mut v = vec![rule("zone", Expr::str(if p.zone.is_empty() { &p.name } else { p.zone })), rule("time on this day", Expr::str(letters(p.kind(noon(&p, n)))))];
    v.extend(coming(&p, n));
    if v.len() == 2 {
        cx.note("The clocks are not changed there");
    }
    done(Expr::list(v))
}
/// `clocks go forward 1 h -> Sunday, 29 March 2026, 2:00 am`, in the time before the change.
fn changed(p: &Place, y: i64) -> impl Iterator<Item = (i64, Expr)> + '_ {
    p.changes(y).into_iter().map(|(t, a, b)| {
        let d = b.ahead - a.ahead;
        (t + a.ahead, rule(format!("clocks go {} {}", if d > 0 { "forward" } else { "back" }, length(d.abs())), moment(t + a.ahead)))
    })
}
/// The next two changes from a day on.
fn coming(p: &Place, n: i64) -> Vec<Expr> {
    let y = date(n)[0];
    (y..=(y + 1).min(*zone::YEARS.end())).flat_map(|y| changed(p, y)).filter(|x| x.0 >= n * DAY).take(2).map(|x| x.1).collect()
}
pub fn changes(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, y) = (place(cx, &a[0])?, year(cx, &a[1])?);
    sourced(cx, y)?;
    // A year has its own changes; from a day on the next ones are of interest
    let v = if a[1].as_i64().is_some() { changed(&p, y).map(|x| x.1).collect() } else { coming(&p, get(&a[1]).0) };
    if v.is_empty() {
        cx.note(say!("{p} keeps {k}", p = p.name, k = letters(p.kind(noon(&p, number(y, 7, 1))))));
        return done(Expr::str("the clocks are not changed"));
    }
    cx.note("In the time that the clocks show just before they are changed");
    done(Expr::list(v))
}
pub fn offset(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, n) = (place(cx, &a[0])?, get(&a[1]).0);
    sourced(cx, date(n)[0])?;
    let t = noon(&p, n);
    zone_note(cx, &p, t);
    done(quantity(Rat::frac(p.kind(t).ahead, 3600), "h"))
}
pub fn difference(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, q, n) = (place(cx, &a[0])?, place(cx, &a[1])?, get(&a[2]).0);
    let y = date(n)[0];
    sourced(cx, y)?;
    cx.spend(100_000)?;
    let at = |n: i64| { let t = noon(&p, n); q.kind(t).ahead - p.kind(t).ahead };
    let d = at(n);
    zone_note(cx, &p, noon(&p, n));
    zone_note(cx, &q, noon(&p, n));
    if d != 0 {
        let (x, y) = if d > 0 { (&q, &p) } else { (&p, &q) };
        cx.note(say!("The clocks in {x} are ahead of those in {y}", x = x.name, y = y.name));
    }
    let mut other: Vec<i64> = (number(y, 1, 1)..=number(y, 12, 31)).map(at).filter(|x| *x != d).collect();
    other.sort_unstable();
    other.dedup();
    if !other.is_empty() {
        cx.note(say!("On other days of {y} it is {o}, because the clocks are not changed on the same days", y, o = other.iter().map(|x| length(x.abs())).collect::<Vec<_>>().join(" or ")));
    }
    done(hours(cx, d.abs()))
}
/// `London, New York and Tokyo`
pub fn read_places(t: &str) -> Option<Expr> {
    let v: Vec<&str> = t.split([',', ';']).flat_map(|t| t.split(" and ")).map(|t| t.trim().trim_start_matches("and ")).filter(|t| !t.is_empty()).collect();
    if v.len() < 2 { None } else { v.into_iter().map(zone::read).collect::<Option<Vec<_>>>().map(Expr::list) }
}
pub fn is_places(e: &Expr) -> bool {
    e.is_list() && (2..=8).contains(&e.len()) && e.args().len() == e.len() && e.args().iter().all(|p| p.as_str().is_some())
}
struct Meeting {
    places: Vec<Place>,
    /// Midnight at the first place.
    start: i64,
    /// Quarter hours of the day at the first place in which all are at work, and between which hours.
    free: Vec<i64>,
    hours: [i64; 2],
}
fn meeting(cx: &mut Cx, a: &[Expr]) -> R<Meeting> {
    let places = a[0].args().iter().map(|p| place(cx, p)).collect::<R<Vec<_>>>()?;
    let n = get(&a[1]).0;
    sourced(cx, date(n)[0])?;
    let hours = match (a[2].len(), a[2].at(0).and_then(|x| x.as_i64()), a[2].at(1).and_then(|x| x.as_i64())) {
        (2, Some(x), Some(y)) if 0 <= x && x < y && y <= 24 => [x, y],
        _ => return cx.refuse(No::Input, "The hours of work are two whole numbers from 0 to 24, such as {9, 17}"),
    };
    cx.spend(100_000)?;
    let start = noon(&places[0], n) - DAY / 2;
    let fits = |k: i64, h: [i64; 2]| places.iter().all(|p| { let (x, y) = (p.local(start + 900 * k).rem_euclid(DAY), p.local(start + 900 * k).rem_euclid(DAY) + 900); x >= h[0] * 3600 && y <= h[1] * 3600 });
    // If there is none, the day is made longer hour by hour
    let mut h = hours;
    loop {
        let free: Vec<i64> = (0..96).filter(|k| fits(*k, h)).collect();
        if !free.is_empty() || h[0] <= 6 && h[1] >= 23 || h != hours && a[2] != Expr::ints(vec![9, 17]) {
            return Ok(Meeting { places, start, free, hours: h });
        }
        h = [(h[0] - 1).max(6), (h[1] + 1).min(23)];
    }
}
fn between(h: [i64; 2]) -> String {
    format!("{} and {}", said(h[0] * 3600 % DAY), said(h[1] * 3600 % DAY))
}
pub fn meeting_times(cx: &mut Cx, a: &[Expr]) -> R {
    let m = meeting(cx, a)?;
    let Some(first) = m.free.first() else {
        return cx.refuse(No::Undefined, "There is no hour of the day at which it is between 6 in the morning and 11 at night in all these places");
    };
    // The first run of quarter hours; a second one, over midnight, is rare and gets a note
    let run = m.free.iter().zip(*first..).take_while(|(a, b)| **a == *b).count() as i64;
    if run < m.free.len() as i64 {
        cx.note("There is a second time on this day, at its other end");
    }
    let asked = a[2].at(0).and_then(|x| x.as_i64()) == Some(m.hours[0]);
    cx.note(if asked { say!("Everywhere between {h}, on {d}", h = between(m.hours), d = a[1]) } else { say!("No time lies within the usual hours of all places. This is between {h} everywhere, on {d}", h = between(m.hours), d = a[1]) });
    let (from, to) = (m.start + 900 * first, m.start + 900 * (first + run));
    done(Expr::list(m.places.iter().map(|p| {
        let day = p.local(from).div_euclid(DAY) - m.places[0].local(from).div_euclid(DAY);
        let far = match day { 0 => "", 1 => ", the next day", _ => ", the day before" };
        rule(&p.name, Expr::str(format!("{} to {}{far}", said(p.local(from).rem_euclid(DAY)), said(p.local(to).rem_euclid(DAY)))))
    }).collect()))
}
/// One bar of 24 hours for each place, with the hours of work and the time that all share.
pub fn meeting_plot(cx: &mut Cx, a: &[Expr]) -> R {
    let m = meeting(cx, a)?;
    let n = m.places.len() as f64;
    let mut p = Picture::new([-7.0, 25.0], [-0.8, 1.5 * n - 0.6]).option("stretch", Expr::sym("True"));
    let bar = |x: i64, y: f64, w: i64| { let (x, w) = (x as f64 / 4.0, w as f64 / 4.0); [[x, y], [x + w, y], [x + w, y + 0.7], [x, y + 0.7]] };
    for (k, q) in m.places.iter().enumerate() {
        let y = 1.5 * (n - 1.0 - k as f64);
        p = p.area(bar(0, y, 96), "faint").text([-0.4, y + 0.2], &*q.name, "ink", -1);
        let colour = |h: i64| {
            let s = q.local(m.start + 900 * h).rem_euclid(DAY);
            if m.free.contains(&h) { "good" } else if (m.hours[0] * 3600..m.hours[1] * 3600).contains(&s) { "series1" } else { "" }
        };
        // Quarters of an hour of one colour are one piece
        let mut from = 0;
        for h in 1..=96 {
            if h == 96 || colour(h) != colour(from) {
                if !colour(from).is_empty() {
                    p = p.area(bar(from, y, h - from), colour(from));
                }
                from = h;
            }
        }
        for h in (0..24).step_by(4) {
            p = p.text([h as f64, y - 0.5], plain(q.local(m.start + 3600 * h).rem_euclid(DAY)), "dim", 1);
        }
    }
    done(p.say(say!("The day in {places}, with the hours of work between {h} and those that all share", places = m.places.iter().map(|p| p.name.as_str()).collect::<Vec<_>>().join(", "), h = between(m.hours))).done())
}
