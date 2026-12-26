//! Players, fields, balls, goals, time and points of the best-known sports, with pictures of their fields.
use crate::common::{is_named, named, note, plain, rule, source, text, value};
use quod_area::{draw::Picture, pack, unit, Cx, No, Out, Pack, Say, R};
use quod_expr::Expr;
use quod_num::Rat;

static SPORTS: Pack = pack!("sports.txt");
static FIELDS: Pack = pack!("fields.txt");
const PLAYERS: usize = 1;
const FIELD: usize = 2;
const BALL: usize = 3;
const GOAL: usize = 4;
const TIME: usize = 5;
const POINTS: usize = 6;

pub fn names(f: &mut dyn FnMut(&str)) { crate::common::known('s', f) }
pub fn read(t: &str) -> Option<Expr> {
    let t = plain(t);
    let w = ["game of ", "sport of "].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(&t);
    let w = [" game", " match", " team", " matches", " games"].iter().find_map(|e| w.strip_suffix(e)).unwrap_or(w);
    named('s', w).map(Expr::str)
}
pub fn is(e: &Expr) -> bool {
    is_named('s', e)
}
fn row(cx: &mut Cx, e: &Expr) -> R<[&'static str; 9]> {
    let Some(l) = SPORTS.text().lines().find(|l| l.split(['|', '\t']).next() == e.as_str()) else { return cx.refuse(No::Input, "This sport is not in the table here") };
    let mut c = l.split('\t');
    let r: [&str; 9] = std::array::from_fn(|_| c.next().unwrap_or(""));
    source(cx, r[8], "the rules of the game, as in December 2026", "facts of the rules, written down for this table");
    Ok(r)
}
/// `length=105 m;width=68 m` as a list; a part without a name is given back by itself.
fn parts(t: &'static str) -> impl Iterator<Item = (&'static str, &'static str)> {
    t.split(';').filter(|p| !p.is_empty()).map(|p| p.split_once('=').unwrap_or(("", p)))
}
fn list(cx: &Cx, r: &[&'static str; 9], k: usize, what: &str) -> R<Vec<Expr>> {
    let v: Vec<Expr> = parts(r[k]).map(|(n, v)| rule(n, value(v))).collect();
    if v.is_empty() { return cx.refuse(No::Undefined, Say::raw(format!("The table here has no {what} for {}", r[0].split('|').next().unwrap_or("")))) }
    Ok(v)
}
fn said(cx: &mut Cx, r: &[&str; 9]) {
    if !r[7].is_empty() { note(cx, r[7]) }
}
pub fn players(cx: &mut Cx, a: &[Expr]) -> R {
    let r = row(cx, &a[0])?;
    let Some((n, more)) = r[PLAYERS].split_once('=').or((!r[PLAYERS].is_empty()).then_some((r[PLAYERS], ""))) else { return cx.refuse(No::Undefined, "Here nobody plays in teams of a fixed size") };
    if r[PLAYERS].contains(';') { return Ok(Out::Done(Expr::list(list(cx, &r, PLAYERS, "team")?))) }
    note(cx, format!("Players of one side{}{more}", if more.is_empty() { "" } else { ", " }));
    if text(&a[0]) == "football" { note(cx, "This is association football, soccer. American football also has 11 on the field, Canadian football 12") } else { said(cx, &r) }
    Ok(Out::Done(value(n)))
}
pub fn field(cx: &mut Cx, a: &[Expr]) -> R {
    let r = row(cx, &a[0])?;
    said(cx, &r);
    if text(&a[0]) == "football" { note(cx, "This is association football, soccer; the field of American football is 120 by 53 1/3 yards") }
    Ok(Out::Done(Expr::list(list(cx, &r, FIELD, "field")?)))
}
/// The area, if the table has one length and one width.
pub fn area(cx: &mut Cx, a: &[Expr]) -> R {
    let r = row(cx, &a[0])?;
    let get = |w: &str| parts(r[FIELD]).find(|p| p.0 == w).and_then(|p| { let (n, u) = p.1.split_once(' ')?; Some((Rat::parse(n)?, u)) });
    let (Some((l, u)), Some((w, v))) = (get("length"), get("width")) else { return cx.refuse(No::Undefined, "This field has no fixed length and width in the table") };
    if u != v { return cx.refuse(No::Undefined, "The length and the width stand in two units") }
    note(cx, format!("{l} {u} times {w} {u}").replace('/', " / "));
    Ok(Out::Done(unit::quantity(Expr::rat(&l * &w), &format!("{u}^2"))))
}
pub fn ball(cx: &mut Cx, a: &[Expr]) -> R {
    let r = row(cx, &a[0])?;
    if matches!(text(&a[0]), "ice hockey" | "badminton" | "curling") { said(cx, &r) }
    if text(&a[0]) == "football" { note(cx, "This is association football, soccer; the ball of American football is 11 to 11.25 inches long and weighs 14 to 15 oz, 397 to 425 g") }
    Ok(Out::Done(Expr::list(list(cx, &r, BALL, "ball")?)))
}
pub fn goal(cx: &mut Cx, a: &[Expr]) -> R {
    let r = row(cx, &a[0])?;
    Ok(Out::Done(Expr::list(list(cx, &r, GOAL, "goal or net")?)))
}
pub fn time(cx: &mut Cx, a: &[Expr]) -> R {
    let r = row(cx, &a[0])?;
    let mut v = list(cx, &r, TIME, "playing time")?;
    let n = |w: &str| parts(r[TIME]).find(|p| p.0 == w).and_then(|p| p.1.split(' ').next()?.parse::<i64>().ok());
    if let (Some(k), Some(m)) = (["halves", "quarters", "periods"].iter().find_map(|w| n(w)), n("minutes in each")) {
        v.insert(0, rule("playing time", unit::quantity((k * m).into(), "min")));
        note(cx, "Without breaks, time that is added at the end and extra time");
    }
    if ["sets", "games", "points of a game", "innings", "ends", "frames"].iter().any(|w| r[TIME].starts_with(w)) { note(cx, "The game has no fixed length; it ends when a side has won so much") }
    said(cx, &r);
    Ok(Out::Done(Expr::list(v)))
}
pub fn points(cx: &mut Cx, a: &[Expr]) -> R {
    let r = row(cx, &a[0])?;
    let v = list(cx, &r, POINTS, "points")?;
    said(cx, &r);
    Ok(Out::Done(Expr::list(v)))
}
/// What gives points, the words for it, the sport that is meant if none is named, and its name in the table.
const ACTS: &[(&str, &str, &str)] = &[
    ("touchdown|td", "american football", "a touchdown"), ("extra point|kick after a touchdown|point after touchdown", "american football", "a kick after a touchdown"), ("two point conversion|2 point conversion", "american football", "a second try from close after a touchdown"), ("safety", "american football", "a safety"), ("field goal", "american football", "a field goal"),
    ("try", "rugby union", "a try"), ("conversion|conversion kick", "rugby union", "a conversion"), ("penalty goal|penalty kick|penalty", "rugby union", "a penalty goal"), ("drop goal|drop kick", "rugby union", "a drop goal"),
    ("free throw", "basketball", "a free throw"), ("basket|two pointer|2 pointer|layup|dunk|slam dunk", "basketball", "a basket"), ("three pointer|3 pointer|three point shot|3 point shot", "basketball", "a basket from behind the three-point line"),
    ("goal", "football", "a goal"), ("win", "football", "a win in a league"), ("draw|tie", "football", "a draw in a league"), ("run", "baseball", "a run"),
    ("red ball|red", "snooker", "red"), ("yellow ball|yellow", "snooker", "yellow"), ("green ball|green", "snooker", "green"), ("brown ball|brown", "snooker", "brown"), ("blue ball|blue", "snooker", "blue"), ("pink ball|pink", "snooker", "pink"), ("black ball|black", "snooker", "black"),
    ("strike", "bowling", "all ten with the first ball"), ("spare", "bowling", "all ten with two balls"), ("perfect game|perfect score", "bowling", "best game"), ("bull|bullseye|bulls eye|inner bull", "darts", "the inner ring, bull"), ("outer bull|single bull|25", "darts", "the outer ring round it"),
    ("behind", "australian rules football", "a behind"), ("six", "cricket", "a ball over the boundary in the air"), ("four", "cricket", "a ball over the boundary along the ground"), ("maximum break|highest break|perfect break", "snooker", "best break without a foul before it"),
];
pub fn read_act(t: &str) -> Option<Expr> {
    let t = plain(t);
    let t = ["a ", "an ", "one "].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(&t);
    ACTS.iter().find_map(|(n, ..)| n.split('|').any(|n| n == t || t.strip_suffix('s') == Some(n)).then(|| Expr::str(n.split('|').next().unwrap_or(""))))
}
pub fn is_act(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| ACTS.iter().any(|(n, ..)| n.split('|').next() == Some(t)))
}
pub fn point(cx: &mut Cx, a: &[Expr]) -> R {
    let Some((_, sport, act)) = ACTS.iter().find(|(n, ..)| n.split('|').next() == a[0].as_str()) else { return cx.refuse(No::Input, "This is not in the list of what gives points") };
    let sport = a[1].as_str().filter(|t| *t != "any").unwrap_or(sport);
    let r = row(cx, &read(sport).unwrap_or_else(|| Expr::str(sport)))?;
    // A goal has other names in other games: `a field goal` is a basket on a court
    let Some((n, v)) = parts(r[POINTS]).find(|p| p.0 == *act) else { return cx.refuse(No::Undefined, Say::raw(format!("In {sport} the table has no {}: {}", text(&a[0]), if r[POINTS].is_empty() { "nothing at all".into() } else { r[POINTS].replace(';', ", ").replace('=', " ") }))) };
    note(cx, format!("In {sport}: {n}"));
    if sport == "rugby union" { note(cx, "In rugby league a try gives 4 points, a conversion and a penalty goal 2, a drop goal 1") }
    Ok(Out::Done(value(v)))
}
pub fn card(cx: &mut Cx, a: &[Expr]) -> R {
    let r = row(cx, &a[0])?;
    let mut v = vec![];
    for (k, what) in [(PLAYERS, "players of a side"), (FIELD, "field"), (BALL, "ball"), (GOAL, "goal or net"), (TIME, "time"), (POINTS, "points")] {
        let p: Vec<String> = parts(r[k]).map(|(n, v)| if n.is_empty() { v.into() } else if k == PLAYERS && !r[k].contains(';') { format!("{n}, {v}") } else { format!("{n} {v}") }).collect();
        if !p.is_empty() { v.push(rule(what, Expr::str(p.join("; ")))) }
    }
    said(cx, &r);
    Ok(Out::Done(Expr::list(v)))
}

// ---------- pictures ----------

/// A line of `fields.txt`: what is drawn, twice if a 2 stands in front, the second time in the other half.
pub fn plan(cx: &mut Cx, a: &[Expr]) -> R {
    let mut l = FIELDS.text().lines().skip_while(|l| l.split('\t').next() != a[0].as_str());
    let Some([_, w, h, u, say]) = l.next().and_then(|l| <[&str; 5]>::try_from(l.split('\t').collect::<Vec<_>>()).ok()) else { return cx.refuse(No::Unsupported, "There is no picture of this field here") };
    row(cx, &a[0])?;
    let (w, h) = (w.parse::<f64>().unwrap_or(1.0), h.parse::<f64>().unwrap_or(1.0));
    let mut p = Picture::new([-0.06 * w, 1.06 * w], [-0.17 * w, h + 0.06 * w]).area([[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]], "tint2").line([[0.0, 0.0], [w, 0.0], [w, h], [0.0, h], [0.0, 0.0]], "ink", 2.0);
    for l in l.take_while(|l| !l.contains('\t')) {
        let (both, l) = l.strip_prefix('2').map_or((false, l), |l| (true, l));
        let mut c = l.split(' ');
        let kind = c.next().unwrap_or("");
        let v: Vec<f64> = c.filter_map(|x| x.parse().ok()).collect();
        for other in [false, true].into_iter().take(1 + both as usize) {
            let x = |x: f64| if other { w - x } else { x };
            let arc = |from: f64, to: f64| (0..=24).map(|k| { let t = (from + (to - from) * k as f64 / 24.0).to_radians(); [x(v[0] + v[2] * t.cos()), v[1] + v[2] * t.sin()] }).collect::<Vec<_>>();
            p = match kind {
                "l" => p.line([[x(v[0]), v[1]], [x(v[2]), v[3]]], "ink", 1.5),
                "n" => p.line([[v[0], v[1]], [v[2], v[3]]], "series1", 3.0),
                "s" => (0..12).fold(p, |p, k| { let at = |k: f64| [x(v[0]), v[1] + (v[3] - v[1]) * k / 12.0]; p.line([at(k as f64 + 0.2), at(k as f64 + 0.8)], "ink", 1.0) }),
                "r" => p.line([[x(v[0]), v[1]], [x(v[2]), v[1]], [x(v[2]), v[3]], [x(v[0]), v[3]]], "ink", 1.5),
                "g" => p.area([[x(v[0]), v[1]], [x(v[2]), v[1]], [x(v[2]), v[3]], [x(v[0]), v[3]]], "series1"),
                "a" => p.line(arc(v[3], v[4]), "ink", 1.5),
                "b" => arc(v[3], v[4]).chunks(2).fold(p, |p, c| p.line(c.to_vec(), "ink", 1.0)),
                "c" => p.circle([x(v[0]), v[1]], v[2], "ink", 1.5),
                "o" => p.circle([x(v[0]), v[1]], v[2], "series1", 2.0),
                _ => p.disc([x(v[0]), v[1]], 2.5, "ink"),
            };
        }
    }
    let sized = |x: f64| if u == "yd" { "53 1/3 yd".into() } else { format!("{x} {u}") };
    let p = p.line([[0.0, -0.05 * w], [w, -0.05 * w]], "dim", 1.0).text([w / 2.0, -0.1 * w], format!("{w} {u}"), "dim", 0).text([w / 2.0, h + 0.03 * w], format!("{} wide", sized(h)), "dim", 0);
    note(cx, "Seen from above, in the right proportions");
    Ok(Out::Done(p.say(Say::raw(say.into())).done()))
}
