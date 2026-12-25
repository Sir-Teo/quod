//! When people lived: ages, birthdays, who was there at the same time.
use crate::table::{alike, all, at, cut, get, on, only_year, person, rule, said_birthday, said_moment, show, when, wikidata, year, years, Person, When, MADE, MONTHS};
use crate::{office, prize};
use quod_area::draw::Picture;
use quod_area::{fold, Cx, No, Out, Say, R};
use quod_expr::Expr;

const OLD: &str = "Old style is the Julian calendar, which some countries kept until the 20th century; the date in brackets is by the calendar of today";
/// `35`, or `35 or 36` if the dates leave two answers, and `about 35` if one of them is about.
fn span(a: When, b: When, about: bool) -> String {
    let (lo, hi) = years(a, b);
    if about { format!("about {hi}") } else if lo == hi { hi.to_string() } else { format!("{lo} or {hi}") }
}
fn age(born: &str, end: &str) -> Option<String> {
    alike(born, end).map(|(a, b, about)| span(a, b, about))
}
fn number(t: String) -> Expr {
    t.parse::<i64>().map_or_else(|_| Expr::str(t), Expr::from)
}
fn days(cx: &mut Cx, t: &str) {
    if t.contains("old style") { cx.note(OLD) }
    if t.starts_with("about") { cx.note("The sources do not agree on the date or do not know it exactly") }
}
/// England and its colonies, Sweden and Russia changed the calendar long after 1582, and our source does not always say which one it means.
fn calendar(cx: &mut Cx, p: &Person, t: &str) {
    let late = [("English", 1752), ("British", 1752), ("Scottish", 1752), ("Welsh", 1752), ("Irish", 1752), ("American", 1752), ("Swedish", 1753), ("Russian", 1917)];
    let until = late.iter().filter(|(l, _)| has(p.about, l)).map(|x| x.1).max();
    if !t.contains("old style") && when(t).zip(until).is_some_and(|((w, _, _), y)| w.d > 0 && (1583..=y).contains(&w.y)) {
        cx.note("Two calendars were in use in these years, and the source does not say which one this date is by. Other books may have it 10 to 13 days earlier or later")
    }
}
fn no_birth<T>(cx: &Cx, p: &Person) -> R<T> {
    cx.refuse(No::Undefined, Say::raw(format!("No birth date of {} is known well enough", p.key)))
}
fn alive(p: &Person) -> bool {
    p.died.is_empty() && when(p.born).is_some_and(|w| w.0.y > 1905)
}
/// Nobody dies in a table: what it says about a living person was true on the day it was made.
fn as_of(cx: &mut Cx, p: &Person) {
    let [y, m, d] = MADE;
    cx.note(Say::raw(format!("{} was alive when the table was made, on {d} {} {y}", p.key, MONTHS[m as usize - 1])));
}
fn date(cx: &mut Cx, a: &[Expr], birth: bool) -> R {
    let p = person(cx, &a[0])?;
    let t = if birth { p.born } else { p.died };
    wikidata(cx);
    if t.is_empty() {
        let alive = !birth && alive(p);
        let [y, m, d] = MADE;
        return cx.refuse(No::Undefined, Say::raw(if alive { format!("{} was alive when the table was made, on {d} {} {y}", p.key, MONTHS[m as usize - 1]) } else { format!("No {} date of {} is known well enough", if birth { "birth" } else { "death" }, p.key) }));
    }
    days(cx, t);
    calendar(cx, p, t);
    Ok(Out::Done(Expr::str(t)))
}
pub fn born(cx: &mut Cx, a: &[Expr]) -> R {
    date(cx, a, true)
}
pub fn died(cx: &mut Cx, a: &[Expr]) -> R {
    date(cx, a, false)
}
pub fn at_death(cx: &mut Cx, a: &[Expr]) -> R {
    let p = person(cx, &a[0])?;
    if alive(p) { return cx.refuse(No::Undefined, Say::raw(format!("{} was alive when the table was made in December 2026", p.key))) }
    let Some(t) = age(p.born, p.died) else { return cx.refuse(No::Undefined, Say::raw(format!("The dates of {} are not known well enough for an age", p.key))) };
    wikidata(cx);
    cx.note(Say::raw(format!("{} was born on {} and died on {}", p.key, p.born, p.died).replace("on about", "about")));
    Ok(Out::Done(number(t)))
}
/// Today, or on another day. Of the dead: the age they reached, and how long ago they were born.
pub fn age_on(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, day) = (person(cx, &a[0])?, on(cx, &a[1])?);
    let Some((b, new, about)) = when(p.born) else { return no_birth(cx, p) };
    let b = new.unwrap_or(b);
    wikidata(cx);
    if (day.y, day.m, day.d) < (b.y, b.m, b.d) { return cx.refuse(No::Input, Say::raw(format!("{} was not born yet on {}", p.key, show(day)))) }
    let end = alike(p.born, p.died).map(|x| x.1);
    if let Some(e) = end.filter(|e| (e.y, e.m, e.d) < (day.y, day.m, day.d)) {
        let reached = age(p.born, p.died).unwrap_or_default();
        return Ok(Out::Done(Expr::list(vec![rule(format!("age at death, {}", show(e)), number(reached)), rule(format!("would be on {}", show(day)), number(span(b, day, about)))])));
    }
    if end.is_none() && !alive(p) { return cx.refuse(No::Undefined, Say::raw(format!("{} is dead, and the day of the death is not known well enough", p.key))) }
    if end.is_none() { as_of(cx, p) }
    Ok(Out::Done(Expr::list(vec![rule(format!("age on {}", show(day)), number(span(b, day, about))), rule("born", Expr::str(p.born))])))
}
/// By the name as it stands in the table. A stranger may be alive, and then the reason is the choice of the table, or simply less known.
pub fn unknown(cx: &mut Cx, a: &[Expr]) -> R {
    let t = fold(a[0].as_str().unwrap_or(""));
    if let Some(p) = a[0].as_str().and_then(at) { return who(cx, &[Expr::call("Entity", vec![Expr::str("Person"), Expr::str(p.key)])]) }
    if office::read(&t).is_some() { return cx.refuse(No::Input, "This question goes with the name of the person. \"who is\" and the office tells the name") }
    if ["president of", "king of", "queen of", "prime minister of", "chancellor of", "emperor of", "leader of", "mayor of", "governor of"].iter().any(|w| t.contains(w)) {
        return cx.refuse(No::Undefined, Say::raw(format!("There is no such office as \"{}\" among the lists here, which have some 50 offices", t.trim_start_matches("the "))));
    }
    cx.refuse(No::Undefined, Say::raw(format!("\"{}\" is not among the {} people of this table. Of living people only holders of public office and winners of prizes are here, and of the dead those who are known in many languages", a[0].as_str().unwrap_or("This"), all().len())))
}
/// How old somebody was at a moment of history, or that there was no such person then.
pub fn age_in(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, m) = (person(cx, &a[0])?, get(&a[1]));
    let Some((b, new, about)) = when(p.born) else { return no_birth(cx, p) };
    let b = if m.y > 1752 { new.unwrap_or(b) } else { b };
    wikidata(cx);
    let (_, hi) = years(b, m);
    if hi < 0 || hi == 0 && m.y < b.y { return Ok(Out::Done(Expr::str(format!("not born yet: {} was born {}", p.key, p.born)))) }
    if let Some((e, _, _)) = when(p.died) {
        if m.y > e.y || m.y == e.y && m.m > e.m && e.m > 0 { return Ok(Out::Done(Expr::str(format!("dead: {} died {}, aged {}", p.key, p.died, age(p.born, p.died).unwrap_or_default())))) }
    } else if m.y > MADE[0] { return cx.refuse(No::Undefined, "That lies in the future of this table") }
    Ok(Out::Done(number(span(b, m, about))))
}
pub fn lifetime(cx: &mut Cx, a: &[Expr]) -> R {
    let p = person(cx, &a[0])?;
    wikidata(cx);
    if alive(p) {
        as_of(cx, p);
        return Ok(Out::Done(Expr::str(format!("since {}", p.born))));
    }
    if p.born.is_empty() && p.died.is_empty() { return cx.refuse(No::Undefined, Say::raw(format!("The dates of {} are not known well enough", p.key))) }
    let or = |t: &'static str| if t.is_empty() { "unknown" } else { t };
    days(cx, p.born);
    if !p.born.starts_with("about") { days(cx, p.died) }
    let aged = age(p.born, p.died).map_or(String::new(), |t| format!(", aged {t}"));
    Ok(Out::Done(Expr::str(format!("{} to {}{aged}", or(p.born), or(p.died)))))
}
fn both<'a>(cx: &mut Cx, a: &[Expr]) -> R<[(&'a Person, When, Option<When>); 2]> {
    let (p, q) = (person(cx, &a[0])?, person(cx, &a[1])?);
    if std::ptr::eq(p, q) { return cx.refuse(No::Input, "Those are not two people") }
    wikidata(cx);
    let one = |cx: &Cx, p: &'a Person| match when(p.born) {
        Some((b, _, _)) => Ok((p, b, when(p.died).map(|d| d.0))),
        None => no_birth(cx, p),
    };
    Ok([one(cx, p)?, one(cx, q)?])
}
pub fn together(cx: &mut Cx, a: &[Expr]) -> R {
    let [(p, b, d), (q, c, e)] = both(cx, a)?;
    for x in [p, q] {
        if x.died.is_empty() && !alive(x) { return cx.refuse(No::Undefined, Say::raw(format!("It is not known when {} died", x.key))) }
    }
    if [p, q].iter().any(|x| x.born.starts_with("about") || x.died.starts_with("about")) { cx.note("Some of these dates are not certain") }
    let from = b.max(c);
    let to = match (d, e) { (Some(x), Some(y)) => Some(x.min(y)), (x, y) => x.or(y) };
    let gone = |x: &Person| if x.died.is_empty() { String::from("today") } else { only_year(x.died) };
    let [s, t] = [p, q].map(|x| format!("{}: {} to {}", x.key, only_year(x.born), gone(x)));
    cx.note(Say::raw(format!("{s}. {t}")));
    Ok(Out::Done(Expr::str(match to {
        Some(t) if t < from => {
            let gap = years(t, from).1;
            format!("no: {} died about {gap} years before {} was born", if d == Some(t) { p.key } else { q.key }, if from == b { p.key } else { q.key }).replace("about 0 years", "less than a year").replace("about 1 years", "about a year")
        }
        Some(t) => format!("yes: both were alive from {} to {}", year(from.y), year(t.y)),
        None => format!("yes: both have lived since {}", year(from.y)),
    })))
}
pub fn longer(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, q) = (person(cx, &a[0])?, person(cx, &a[1])?);
    let old = |p: &Person| alike(p.born, p.died).filter(|d| !d.2).map(|(b, d, _)| years(b, d)).filter(|y| y.0 == y.1).map(|y| y.0);
    let (Some(x), Some(y)) = (old(p), old(q)) else { return cx.refuse(No::Undefined, "One of the two is alive, or the days of birth and death are not known well enough") };
    wikidata(cx);
    let (p, x, q, y) = if x < y { (q, y, p, x) } else { (p, x, q, y) };
    Ok(Out::Done(Expr::str(if x == y { format!("both died at {x}: {} and {}", p.key, q.key) } else { format!("{}, who died at {x}. {} died at {y}", p.key, q.key) })))
}
pub fn first(cx: &mut Cx, a: &[Expr]) -> R {
    let [(p, b, _), (q, c, _)] = both(cx, a)?;
    let ((x, s), (y, t)) = if b <= c { ((p, b), (q, c)) } else { ((q, c), (p, b)) };
    let (lo, hi) = years(s, t);
    if b.y == c.y && (b.m == 0 || c.m == 0) || p.born == q.born { return cx.refuse(No::Undefined, Say::raw(format!("Both were born in {}, and more is not known", year(b.y)))) }
    let by = match (lo, hi) { (0, 0) => String::from("less than a year"), (1, 1) => "1 year".into(), (l, h) if l == h => format!("{h} years"), (l, h) => format!("{l} or {h} years") };
    Ok(Out::Done(Expr::str(format!("{} was born first, on {}, and {} {by} later, on {}", x.key, x.born, y.key, y.born).replace("on about", "about"))))
}
fn line(p: &Person) -> Expr {
    let life = match (p.born.is_empty(), p.died.is_empty()) {
        (false, false) => format!("{} to {}", only_year(p.born), only_year(p.died)),
        (false, true) => format!("born {}", only_year(p.born)),
        (true, false) => format!("died {}", only_year(p.died)),
        _ => String::new(),
    };
    let about = if p.about.is_empty() { role(p) } else { p.about.into() };
    rule(p.key, Expr::str([life, about].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join(", ")))
}
/// What a person is known for by office or prize, for those without a description of their own.
fn role(p: &Person) -> String {
    office::of(p.key).map(|t| t.office.to_string()).chain(prize::of(p.key).map(|w| format!("{} {}", prize::title(w.prize), w.year))).next().unwrap_or_default()
}
fn listed(cx: &mut Cx, mut v: Vec<&'static Person>, none: String) -> R {
    if v.is_empty() { return cx.refuse(No::Undefined, Say::raw(none)) }
    wikidata(cx);
    cut(cx, &mut v, 25);
    cx.note("Of the people in this table, those written about in most languages first: about 4,000 of the dead, and of the living holders of public office and winners of prizes");
    Ok(Out::Done(Expr::list(v.into_iter().map(line).collect())))
}
fn on_day(cx: &mut Cx, a: &[Expr], birth: bool) -> R {
    let t = said_birthday(&a[0]);
    let (d, m) = t.split_once(' ').and_then(|(d, m)| Some((d.parse().unwrap_or(0), MONTHS.iter().position(|x| *x == m)? as i64 + 1))).unwrap_or((0, 0));
    let hit = |p: &&Person| when(if birth { p.born } else { p.died }).is_some_and(|(w, new, _)| { let w = new.unwrap_or(w); (w.m, w.d) == (m, d) });
    let word = if birth { "was born" } else { "died" };
    listed(cx, all().iter().filter(hit).collect(), format!("Nobody in the table {word} on {t}"))
}
pub fn born_on(cx: &mut Cx, a: &[Expr]) -> R {
    on_day(cx, a, true)
}
pub fn died_on(cx: &mut Cx, a: &[Expr]) -> R {
    on_day(cx, a, false)
}
fn in_time(cx: &mut Cx, a: &[Expr], birth: bool) -> R {
    let m = get(&a[0]);
    let hit = |p: &&Person| when(if birth { p.born } else { p.died }).is_some_and(|(w, new, about)| [Some(w), new].into_iter().flatten().any(|w| !about && w.y == m.y && (m.m == 0 || w.m == m.m) && (m.d == 0 || w.d == m.d)));
    let word = if birth { "was born" } else { "died" };
    listed(cx, all().iter().filter(hit).collect(), format!("Nobody in the table {word} in {}", said_moment(&a[0])))
}
pub fn born_in(cx: &mut Cx, a: &[Expr]) -> R {
    in_time(cx, a, true)
}
pub fn died_in(cx: &mut Cx, a: &[Expr]) -> R {
    in_time(cx, a, false)
}
/// Whole words of a place or a profession.
fn has(t: &str, w: &str) -> bool {
    let (t, w) = (fold(t), fold(w));
    format!(" {} ", t.replace([',', '-'], " ").replace("  ", " ")).contains(&format!(" {} ", w.trim()))
}
pub fn from(cx: &mut Cx, a: &[Expr]) -> R {
    let place = a[0].as_str().unwrap_or("").trim().to_string();
    let v: Vec<_> = all().iter().filter(|p| !p.from.is_empty() && has(p.from, &place)).collect();
    if v.is_empty() { return cx.refuse(No::Undefined, Say::raw(format!("The table has nobody whose birthplace is called {place}. It knows towns and villages, not countries"))) }
    cx.note("By the name of the birthplace alone, so two towns of one name are taken together, and a suburb or a village has its own name");
    listed(cx, v, String::new())
}
/// The plural of a profession as it is asked for, in the singular.
pub fn read_job(t: &str) -> Option<Expr> {
    let t = fold(t);
    let t = t.trim().trim_end_matches('?').trim_start_matches("the ");
    if t.len() < 4 || !t.chars().all(|c| c.is_alphabetic() || c == ' ') { return None }
    let one = t.strip_suffix("women").map(|w| format!("{w}woman")).or(t.strip_suffix("men").map(|w| format!("{w}man"))).or(t.strip_suffix("ies").map(|w| format!("{w}y"))).or(t.strip_suffix("sses").map(|w| format!("{w}ss"))).or(t.strip_suffix('s').map(String::from))?;
    JOBS.contains(&one.as_str()).then(|| Expr::str(one))
}
pub fn is_job(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| JOBS.contains(&t))
}
/// Professions that people ask for and that the table has often enough.
const JOBS: &[&str] = &["mathematician", "physicist", "chemist", "biologist", "astronomer", "philosopher", "composer", "painter", "sculptor", "architect", "poet", "writer", "novelist", "playwright", "singer", "actor", "film director", "explorer", "inventor",
    "engineer", "economist", "historian", "psychologist", "astronaut", "cosmonaut", "nurse", "pianist", "violinist", "photographer", "theologian", "botanist", "geographer", "geologist", "journalist", "lawyer", "logician", "computer scientist", "statistician", "racing driver", "boxer", "chess player", "sociologist", "anthropologist"];
pub fn doing(cx: &mut Cx, a: &[Expr]) -> R {
    let job = a[0].as_str().unwrap_or("").to_string();
    let v = all().iter().filter(|p| has(p.about, &job) || p.job.split(", ").take(2).any(|j| has(j, &job))).collect();
    cx.note("Fame here is the number of languages in which the encyclopedia Wikipedia has an article, which says nothing about merit");
    listed(cx, v, format!("The table has no {job}"))
}
pub fn who(cx: &mut Cx, a: &[Expr]) -> R {
    let p = person(cx, &a[0])?;
    wikidata(cx);
    let mut v = vec![];
    if !p.about.is_empty() { v.push(rule("known as", Expr::str(p.about))) }
    if !p.born.is_empty() { v.push(rule("born", Expr::str(if p.from.is_empty() { p.born.into() } else { format!("{}, {}", p.born, p.from) }))) }
    if !p.died.is_empty() { v.push(rule("died", Expr::str(p.died))) }
    if let Some(t) = age(p.born, p.died) { v.push(rule("age at death", number(t))) }
    v.extend(office::of(p.key).map(|t| rule(t.office, Expr::str(t.time()))));
    v.extend(prize::of(p.key).map(|w| rule(prize::title(w.prize), Expr::from(w.year))));
    if alive(p) { as_of(cx, p) }
    Ok(Out::Done(Expr::list(v)))
}
/// One or two lives as bars over the years, with offices and prizes on them.
pub fn bars(cx: &mut Cx, a: &[Expr]) -> R {
    let mut v = vec![];
    for e in a {
        let p = person(cx, e)?;
        let Some((b, _, _)) = when(p.born) else { return no_birth(cx, p) };
        let end = match when(p.died) { Some(d) => d.0, None if alive(p) => When { y: MADE[0], m: MADE[1], d: MADE[2] }, None => return cx.refuse(No::Undefined, Say::raw(format!("It is not known when {} died", p.key))) };
        v.push((p, b, end));
    }
    wikidata(cx);
    let at = |w: When| (w.y + (w.y < 0) as i64) as f64 + (w.m.max(1) - 1) as f64 / 12.0 + w.d as f64 / 366.0;
    let (from, to) = v.iter().fold((f64::MAX, f64::MIN), |(l, h), x| (l.min(at(x.1)), h.max(at(x.2) + 0.5)));
    let w = (to - from).max(1.0);
    let step = [5.0, 10.0, 20.0, 50.0, 100.0, 200.0, 500.0].into_iter().find(|s| w / s <= 9.0).unwrap_or(1000.0);
    let high = v.len() as f64;
    let mut pic = Picture::new([from - 0.04 * w, to + 0.04 * w], [-0.35, high * 1.05]).option("stretch", Expr::sym("True"));
    let mut t = (from / step).ceil() * step;
    while t <= to {
        pic = pic.line([[t, 0.0], [t, high]], "faint", 1.0).text([t, -0.17], year(if t <= 0.0 { t as i64 - 1 } else { t as i64 }), "dim", 0);
        t += step;
    }
    let mut said = vec![];
    for (k, (p, b, e)) in v.iter().enumerate() {
        let y = high - 1.0 - k as f64;
        let bar = |x: f64, z: f64, lo: f64, hi: f64| [[x, y + lo], [z, y + lo], [z, y + hi], [x, y + hi]];
        pic = pic.area(bar(at(*b), at(*e), 0.18, 0.5), ["series1", "series2"][k % 2]).text([at(*b), y + 0.8], format!("{}, {} to {}", p.key, only_year(p.born), if p.died.is_empty() { "today".into() } else { only_year(p.died) }), "ink", 1);
        for t in office::of(p.key) {
            if let Some(((s, _, _), end)) = when(t.from).map(|s| (s, when(t.to).map_or(*e, |x| x.0))) {
                pic = pic.area(bar(at(s), at(end), 0.05, 0.18), "series3").text([at(s), y + 0.62], t.office.split(" of ").next().unwrap_or("").to_string(), "dim", 1);
            }
        }
        for x in prize::of(p.key) {
            pic = pic.disc([x.year as f64 + 0.5, y + 0.34], 4.0, "series3");
        }
        said.push(format!("{} lived from {} to {}", p.key, only_year(p.born), if p.died.is_empty() { "today".into() } else { only_year(p.died) }));
    }
    cx.note("The narrow bars are years in office, the dots prizes");
    Ok(Out::Done(pic.say(Say::raw(said.join(". "))).done()))
}
