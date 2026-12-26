//! Matches of the national football teams of men since 1872.
use crate::common::{and, count, is_named, named, note, rule, source, text};
use quod_area::{pack, Cx, No, Out, Pack, Say, R};
use quod_expr::Expr;

static MATCHES: Pack = pack!("matches.txt");
const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

/// For the index: a text without one of these is none of this kind.
pub fn names(f: &mut dyn FnMut(&str)) {
    crate::common::known('t', f)
}
pub fn read(t: &str) -> Option<Expr> {
    let t = t.trim();
    let t = [" national football team", " national team", " football team", " soccer team"].iter().find_map(|e| t.to_lowercase().strip_suffix(e).map(String::from)).unwrap_or(t.into());
    named('t', &t).map(Expr::str)
}
pub fn is(e: &Expr) -> bool {
    is_named('t', e)
}
#[derive(Clone, Copy)]
struct Match {
    day: [i64; 3],
    /// The teams and their goals, the first one at home unless the match was in another country.
    side: [usize; 2],
    goals: [i64; 2],
    cup: usize,
    land: Option<usize>,
    /// Who won the shoot-out: 0 nobody, 1 or 2.
    pens: u8,
}
struct Book {
    teams: Vec<&'static str>,
    cups: Vec<&'static str>,
    lands: Vec<&'static str>,
}
fn book() -> Book {
    let mut l = MATCHES.text().lines().map(|l| l.split('|').collect());
    Book { teams: l.next().unwrap_or_default(), cups: l.next().unwrap_or_default(), lands: l.next().unwrap_or_default() }
}
fn all() -> impl Iterator<Item = Match> {
    MATCHES.text().lines().skip(3).flat_map(|l| {
        let (y, v) = l.split_once(':').unwrap_or(("0", ""));
        let y: i64 = y.parse().unwrap_or(0);
        v.split(';').filter_map(move |m| {
            let mut c = m.split(',');
            let day: i64 = c.next()?.parse().ok()?;
            let mut n = || c.next().and_then(|x| x.parse::<usize>().ok());
            let (a, b, g, h, cup) = (n()?, n()?, n()?, n()?, n()?);
            let (land, pens) = (n(), n());
            Some(Match { day: [y, day / 100, day % 100], side: [a, b], goals: [g as i64, h as i64], cup, land, pens: pens.unwrap_or(0) as u8 })
        })
    })
}
impl Match {
    /// Seen from one team: its goals, the goals of the others, who they were.
    fn of(&self, t: usize) -> Option<(i64, i64, usize)> {
        let k = self.side.iter().position(|s| *s == t)?;
        Some((self.goals[k], self.goals[1 - k], self.side[1 - k]))
    }
    fn say(&self, b: &Book) -> String {
        let [y, m, d] = self.day;
        let pens = match self.pens { 0 => String::new(), k => format!(", {} won on penalties", b.teams[self.side[k as usize - 1]]) };
        format!("{} {}-{} {}{pens}, {d} {} {y}, {}{}", b.teams[self.side[0]], self.goals[0], self.goals[1], b.teams[self.side[1]], MONTHS[(m - 1) as usize % 12], b.cups[self.cup], self.land.map_or(String::new(), |l| format!(", in {}", b.lands[l])))
    }
}
fn begin(cx: &mut Cx) -> Book {
    source(cx, "International football results from 1872 to 2026, Mart Jürisoo", "matches of the national teams of men, up to 17 November 2026", "CC0 1.0");
    note(cx, "Full internationals of men up to 17 November 2026. Penalty shoot-outs count as draws; a team has the matches of its forerunner: Germany those of West Germany, Russia those of the Soviet Union. An association may count a few matches more or less");
    book()
}
fn team(cx: &mut Cx, b: &Book, e: &Expr) -> R<usize> {
    match b.teams.iter().position(|t| Some(*t) == e.as_str()) {
        Some(k) => Ok(k),
        None => cx.refuse(No::Input, "There is no match of this team in the table"),
    }
}
#[derive(Default)]
struct Sum { n: i64, won: i64, drawn: i64, lost: i64, goals: i64, against: i64 }
fn sum(v: &[Match], t: usize) -> Sum {
    v.iter().filter_map(|m| m.of(t)).fold(Sum::default(), |s, (g, h, _)| Sum { n: s.n + 1, won: s.won + (g > h) as i64, drawn: s.drawn + (g == h) as i64, lost: s.lost + (g < h) as i64, goals: s.goals + g, against: s.against + h })
}
fn between(cx: &mut Cx, b: &Book, a: &[Expr]) -> R<(usize, usize, Vec<Match>)> {
    let (s, t) = (team(cx, b, &a[0])?, team(cx, b, &a[1])?);
    if s == t { return cx.refuse(No::Input, "A team does not play against itself") }
    let v: Vec<Match> = all().filter(|m| m.side == [s, t] || m.side == [t, s]).collect();
    if v.is_empty() { return cx.refuse(No::Undefined, Say::raw(format!("{} and {} have not played each other in the table, which goes to 17 November 2026", b.teams[s], b.teams[t]))) }
    Ok((s, t, v))
}
pub fn against(cx: &mut Cx, a: &[Expr]) -> R {
    let b = begin(cx);
    let (s, t, v) = between(cx, &b, a)?;
    let x = sum(&v, s);
    let n = |t: String, k: i64| rule(t, Expr::from(k));
    Ok(Out::Done(Expr::list(vec![n("matches".into(), x.n), n(format!("won by {}", b.teams[s]), x.won), n("draws".into(), x.drawn), n(format!("won by {}", b.teams[t]), x.lost), rule("goals", Expr::str(format!("{} to {}", x.goals, x.against))), rule("first", Expr::str(v[0].say(&b))), rule("last", Expr::str(v[v.len() - 1].say(&b)))])))
}
/// The last matches of a team, or of two against each other.
pub fn last(cx: &mut Cx, a: &[Expr]) -> R {
    let b = begin(cx);
    let t = team(cx, &b, &a[0])?;
    let v: Vec<Match> = all().filter(|m| m.of(t).is_some()).collect();
    note(cx, "The latest first");
    Ok(Out::Done(Expr::list(v.iter().rev().take(5).map(|m| Expr::str(m.say(&b))).collect())))
}
pub fn meetings(cx: &mut Cx, a: &[Expr]) -> R {
    let b = begin(cx);
    let (_, _, v) = between(cx, &b, a)?;
    let y = a[2].as_i64().unwrap_or(0);
    let some: Vec<&Match> = v.iter().filter(|m| y == 0 || m.day[0] == y).collect();
    if some.is_empty() {
        let near = v.iter().min_by_key(|m| (m.day[0] - y).abs()).map_or(String::new(), |m| m.say(&b));
        return cx.refuse(No::Undefined, Say::raw(format!("They did not play each other in {y}. The nearest match: {near}")));
    }
    if some.len() > 15 { note(cx, format!("The last 15 of {}", some.len())) }
    Ok(Out::Done(if let [m] = some[..] { Expr::str(m.say(&b)) } else { Expr::list(some.iter().rev().take(15).map(|m| Expr::str(m.say(&b))).collect()) }))
}
pub fn record(cx: &mut Cx, a: &[Expr]) -> R {
    let b = begin(cx);
    let t = team(cx, &b, &a[0])?;
    let v: Vec<Match> = all().filter(|m| m.of(t).is_some()).collect();
    let r = |n: &str, v: &[Match]| { let x = sum(v, t); rule(n, Expr::str(format!("{}: {} won, {} drawn, {} lost, goals {} to {}", count(x.n as usize, "match").replace("matchs", "matches"), x.won, x.drawn, x.lost, x.goals, x.against))) };
    let cup: Vec<Match> = v.iter().copied().filter(|m| b.cups[m.cup] == "FIFA World Cup").collect();
    let mut l = vec![r("all matches", &v)];
    if !cup.is_empty() {
        l.push(r("at World Cups", &cup));
        let mut y: Vec<String> = cup.iter().map(|m| m.day[0].to_string()).collect();
        y.dedup();
        l.push(rule("World Cups", Expr::str(format!("{}: {}", y.len(), and(&y)))));
    }
    let best = |s: i64| v.iter().filter_map(|m| m.of(t).map(|(g, h, _)| (s * (g - h), m))).max_by_key(|x| x.0).filter(|x| x.0 > 0).map(|x| x.1);
    if let Some(m) = best(1) { l.push(rule("highest win", Expr::str(m.say(&b)))) }
    if let Some(m) = best(-1) { l.push(rule("highest defeat", Expr::str(m.say(&b)))) }
    l.push(rule("first match", Expr::str(v[0].say(&b))));
    Ok(Out::Done(Expr::list(l)))
}
/// One year, or one World Cup.
pub fn year(cx: &mut Cx, a: &[Expr]) -> R {
    let b = begin(cx);
    let t = team(cx, &b, &a[0])?;
    let y = a[1].as_i64().unwrap_or(0);
    let cup = text(&a[2]) == "World Cup";
    let v: Vec<Match> = all().filter(|m| m.day[0] == y && m.of(t).is_some() && (!cup || b.cups[m.cup] == "FIFA World Cup")).collect();
    if v.is_empty() { return cx.refuse(No::Undefined, Say::raw(format!("{} has no match {} {y} in the table", b.teams[t], if cup { "at a World Cup in" } else { "in" }))) }
    let x = sum(&v, t);
    note(cx, format!("{}: {} won, {} drawn, {} lost, goals {} to {}", count(x.n as usize, "match").replace("matchs", "matches"), x.won, x.drawn, x.lost, x.goals, x.against));
    Ok(Out::Done(Expr::list(v.iter().take(40).map(|m| Expr::str(m.say(&b))).collect())))
}
pub fn biggest(cx: &mut Cx, _: &[Expr]) -> R {
    let b = begin(cx);
    let mut v: Vec<Match> = all().collect();
    v.sort_by_key(|m| -(m.goals[0] - m.goals[1]).abs());
    note(cx, "Matches between countries, with those of teams outside FIFA");
    Ok(Out::Done(Expr::list(v.iter().take(5).map(|m| Expr::str(m.say(&b))).collect())))
}
