//! World records in athletics and swimming, and the distances of races.
use crate::common::{note, plain, rule, source, text, value, DAY};
use quod_area::{pack, unit, Cx, No, Out, Pack, Say, R};
use quod_expr::Expr;
use quod_num::{Int, Rat};

static RECORDS: Pack = pack!("records.txt");
/// Events that are no plain distance, with the names that people give them. The first one stands in the table.
const EVENTS: &[&str] = &[
    "Mile|1 mile|one mile|mile run|1 mile run", "Half marathon|half-marathon|21 km", "Marathon|42 km", "High jump|highjump", "Pole vault|pole-vault", "Long jump|longjump", "Triple jump", "Shot put|shotput|shot", "Discus throw|discus", "Hammer throw|hammer", "Javelin throw|javelin", "Decathlon", "Heptathlon", "One hour (track)|one hour run|hour run|1 hour run", "3000 m steeplechase|steeplechase|3000 m hurdles", "110 m hurdles|sprint hurdles", "100 m hurdles", "400 m hurdles",
    "4 × 100 m relay|4x100 m relay|4x100|4x100 m|4 x 100 m relay|4x100m relay|sprint relay", "4 × 400 m relay|4x400 m relay|4x400|4x400 m|4 x 400 m relay|4x400m relay", "5 km (road)|5 km|5k", "10 km (road)|10 km|10k", "100 km (road)|100 km|100k", "20 km walk (road)|20 km walk|20 km race walk", "35 km walk (road)|35 km walk", "50 km walk (road)|50 km walk|50 km race walk",
    "4 × 100 m freestyle relay|4x100 m freestyle relay|4x100 m freestyle", "4 × 200 m freestyle relay|4x200 m freestyle relay|4x200 m freestyle", "4 × 100 m medley relay|4x100 m medley relay|medley relay",
];
const RUNS: [&str; 10] = ["100 m", "200 m", "400 m", "800 m", "1000 m", "1500 m", "2000 m", "3000 m", "5000 m", "10,000 m"];
const STROKES: [(&str, &str); 6] = [("freestyle", "freestyle"), ("crawl", "freestyle"), ("swimming", "freestyle"), ("backstroke", "backstroke"), ("breaststroke", "breaststroke"), ("butterfly", "butterfly")];
const LAPS: [(&str, &[&str]); 5] = [("freestyle", &["50 m", "100 m", "200 m", "400 m", "800 m", "1500 m"]), ("backstroke", &["50 m", "100 m", "200 m"]), ("breaststroke", &["50 m", "100 m", "200 m"]), ("butterfly", &["50 m", "100 m", "200 m"]), ("individual medley", &["200 m", "400 m"])];

/// `100m sprint`, `men's marathon`, `200 metres freestyle` as {event, who}.
pub fn read(t: &str) -> Option<Expr> {
    let t = plain(t);
    let mut who = "both";
    let mut w: Vec<String> = vec![];
    for x in t.split(' ') {
        match x {
            "mens" | "men" | "male" => who = "men",
            "womens" | "women" | "female" | "ladies" => who = "women",
            "the" | "a" | "race" | "for" | "event" | "outdoor" => {}
            "meters" | "metres" | "meter" | "metre" => w.push("m".into()),
            "kilometers" | "kilometres" | "kilometer" | "kilometre" => w.push("km".into()),
            "medley" if !w.iter().any(|x| x == "relay" || x == "individual") && t.contains("individual") => w.push(x.into()),
            // 100m, 1500m, 4x100m
            x if x.len() > 1 && x.ends_with('m') && !x.ends_with("km") && x[..x.len() - 1].ends_with(|c: char| c.is_ascii_digit()) => w.extend([x[..x.len() - 1].into(), "m".into()]),
            x if x.len() > 2 && x.ends_with("km") && x[..x.len() - 2].ends_with(|c: char| c.is_ascii_digit()) => w.extend([x[..x.len() - 2].into(), "km".into()]),
            x => w.push(x.into()),
        }
    }
    let t = w.join(" ").replace("10 000 m", "10000 m").replace("5 000 m", "5000 m");
    let made = |e: &str| Some(Expr::list(vec![Expr::str(e), Expr::str(who)]));
    if let Some(e) = EVENTS.iter().find(|e| e.split('|').any(|n| plain(n) == t)) { return made(e.split('|').next()?) }
    let run = ["", " sprint", " run", " dash", " running", " track"].iter().find_map(|e| { let n = t.strip_suffix(e)?; if n == "10000 m" { Some("10,000 m") } else { RUNS.into_iter().find(|r| *r == n) } });
    if let Some(e) = run { return made(e) }
    if let Some((_, s)) = STROKES.iter().find(|s| t.ends_with(&format!(" {}", s.0))) {
        let way = t.rsplit_once(' ')?.0;
        return LAPS.iter().find(|l| l.0 == *s)?.1.contains(&way).then(|| made(&format!("{way} {s}")))?;
    }
    let way = t.strip_suffix(" individual medley").or(t.strip_suffix(" medley"))?;
    LAPS[4].1.contains(&way).then(|| made(&format!("{way} individual medley")))?
}
pub fn is(e: &Expr) -> bool {
    matches!(e.args_of("List"), Some([n, w]) if matches!(w.as_str(), Some("both" | "men" | "women")) && n.as_str().is_some_and(|n| EVENTS.iter().any(|e| e.split('|').next() == Some(n)) || RUNS.contains(&n) || LAPS.iter().any(|(s, l)| n.strip_suffix(s).is_some_and(|w| l.contains(&w.trim_end())))))
}
pub fn said(e: &Expr) -> String {
    let who = text(&e.args()[1]);
    format!("{}{}", text(&e.args()[0]), if who == "both" { String::new() } else { format!(", {who}") })
}
/// Whether it is swimming, men or women, event, mark, who, country, day, place.
fn rows() -> impl Iterator<Item = [&'static str; 8]> {
    RECORDS.text().lines().filter_map(|l| l.split('\t').collect::<Vec<_>>().try_into().ok())
}
const SHORT: &[(&str, &str)] = &[("JAM", "Jamaica"), ("RSA", "South Africa"), ("KEN", "Kenya"), ("MAR", "Morocco"), ("GBR", "Great Britain"), ("NOR", "Norway"), ("UGA", "Uganda"), ("ETH", "Ethiopia"), ("LTU", "Lithuania"), ("USA", "United States"), ("BRA", "Brazil"), ("CUB", "Cuba"), ("SWE", "Sweden"), ("URS", "Soviet Union"), ("CZE", "Czech Republic"), ("FRA", "France"), ("JPN", "Japan"), ("ITA", "Italy"), ("GDR", "East Germany"), ("TCH", "Czechoslovakia"), ("RUS", "Russia"), ("AUS", "Australia"), ("CHN", "China"), ("NED", "Netherlands"), ("UKR", "Ukraine"), ("VEN", "Venezuela"), ("POL", "Poland"), ("ESP", "Spain")];
fn land(t: &'static str) -> &'static str {
    SHORT.iter().find(|s| s.0 == t).map_or(t, |s| s.1)
}
fn found(cx: &mut Cx, e: &Expr) -> R<Vec<[&'static str; 8]>> {
    let (n, who) = (text(&e.args()[0]), text(&e.args()[1]));
    let v: Vec<_> = rows().filter(|r| (r[2] == n || r[2].strip_prefix(n).is_some_and(|x| x.starts_with(", "))) && (who == "both" || r[1] == who)).collect();
    if v.is_empty() { return cx.refuse(No::Undefined, Say::raw(format!("There is no world record of {} for {n} in the table", if who == "both" { "men or women" } else { who }))) }
    let (who, what) = if v[0][0] == "swimming" { ("Swimming World", "world records in swimming, long course, December 2026") } else { ("Track & Field News", "world records in athletics, December 2026") };
    source(cx, who, what, "facts, looked up mark by mark");
    note(cx, format!("As of {DAY}{}", if v[0][0] == "swimming" { ", in a pool of 50 m" } else { "" }));
    Ok(v)
}
pub fn record(cx: &mut Cx, a: &[Expr]) -> R {
    let v = found(cx, &a[0])?;
    let mut both = false;
    let l = v.iter().map(|r| {
        let more = r[2].strip_prefix(text(&a[0].args()[0])).unwrap_or("");
        both |= !more.is_empty();
        // 9.58 and 1:40.91 as clocks show them, with a unit where the number alone would say nothing
        let mark = if r[3].contains([':', ' ']) { r[3].to_string() } else { format!("{} s", r[3]) };
        rule(format!("{}{}", r[1], more.replace(", women alone", " alone")), Expr::str(format!("{mark}, {} ({}), {}, {}", r[4], land(r[5]), r[6], r[7])))
    }).collect();
    if both { note(cx, "On the road women have two records: one for races with women only and one for races with men, who can set the pace") }
    Ok(Out::Done(Expr::list(l)))
}
pub fn holder(cx: &mut Cx, a: &[Expr]) -> R {
    let v = found(cx, &a[0])?;
    Ok(Out::Done(if v.len() == 1 { Expr::str(v[0][4]) } else { Expr::list(v.iter().map(|r| rule(format!("{}{}", r[1], r[2].strip_prefix(text(&a[0].args()[0])).unwrap_or("").replace(", women alone", " alone")), Expr::str(r[4]))).collect()) }))
}
/// What is behind the marks: seconds, if it is a time.
fn seconds(t: &str) -> Option<Rat> {
    if t.contains(' ') { return None }
    t.split(':').try_fold(Rat::zero(), |s, p| Some(&(&s * &Rat::from(60)) + &Rat::parse(p)?))
}
/// Metres of an event, if it is a race.
fn metres(n: &str) -> Option<Rat> {
    let n = n.replace(',', "").replace(" (road)", "");
    match &n[..] {
        "Mile" => return Rat::parse("1609.344"),
        "Marathon" => return Some(Rat::from(42195)),
        "Half marathon" => return Rat::parse("21097.5"),
        _ => {}
    }
    let (relay, n) = n.strip_prefix("4 × ").map_or((1, &n[..]), |r| (4, r));
    let mut w = n.split(' ');
    let (x, u) = (Rat::parse(w.next()?)?, w.next()?);
    Some(&x * &Rat::from(relay * match u { "m" => 1, "km" => 1000, _ => return None }))
}
pub fn speed(cx: &mut Cx, a: &[Expr]) -> R {
    let v = found(cx, &a[0])?;
    let mut l = vec![];
    for r in &v {
        let (Some(m), Some(s)) = (metres(text(&a[0].args()[0])), seconds(r[3])) else { return cx.refuse(No::Undefined, "Only races have a speed") };
        let kmh = &(&m * &Rat::frac(18, 5)) * &s.recip();
        l.push(rule(format!("{}{}", r[1], r[2].strip_prefix(text(&a[0].args()[0])).unwrap_or("")), unit::quantity(Expr::rat(Rat::new((&(&kmh * &Rat::from(100)) + &Rat::frac(1, 2)).floor(), Int::from(100))), "km/h")));
    }
    note(cx, "The average over the whole race, rounded to hundredths. A sprinter is slower at the start and faster later");
    Ok(Out::Done(Expr::list(l)))
}

// ---------- distances ----------

const RACES: &[(&str, &str, &str)] = &[
    ("marathon|full marathon|marathon race|marathon run|olympic marathon", "42.195 km", "42 km and 195 m, about 26.2 miles, fixed since 1921; it is the way from Windsor Castle to the royal box at the Games of London in 1908"),
    ("half marathon", "21.0975 km", "Half of a marathon, about 13.1 miles"), ("5k|5 k|5k run|5k race", "5 km", "About 3.1 miles"), ("10k|10 k|10k run|10k race", "10 km", "About 6.2 miles"), ("ultramarathon|ultra marathon|ultra", "", "Every race that is longer than a marathon of 42.195 km; 50 km, 50 miles, 100 km and 100 miles are usual"),
    ("metric mile", "1500 m", "The race of 1500 m; a mile is 1609.344 m"), ("mile race|mile run", "1609.344 m", "Four laps of a track and 9.344 m"), ("steeplechase", "3000 m", "With 28 barriers and 7 jumps over water"),
    ("ironman|ironman triathlon|full ironman", "swimming 2.4 miles, cycling 112 miles, running 26.2 miles", "140.6 miles together, about 226 km"), ("half ironman|ironman 70 3|70 3", "swimming 1.2 miles, cycling 56 miles, running 13.1 miles", "70.3 miles together, about 113 km"),
    ("olympic triathlon|triathlon|standard triathlon", "swimming 1.5 km, cycling 40 km, running 10 km", "51.5 km together"), ("sprint triathlon", "swimming 750 m, cycling 20 km, running 5 km", "25.75 km together"),
];
pub fn read_way(t: &str) -> Option<Expr> {
    let t = plain(t);
    let t = ["a ", "an "].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(&t);
    let one = t.strip_suffix('s').unwrap_or(t);
    RACES.iter().find_map(|r| r.0.split('|').any(|n| n == t || n == one).then(|| Expr::str(r.0.split('|').next().unwrap_or(""))))
}
pub fn is_way(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| RACES.iter().any(|r| r.0.split('|').next() == Some(t)))
}
pub fn way(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(r) = RACES.iter().find(|r| r.0.split('|').next() == a[0].as_str()) else { return cx.refuse(No::Input, "This race is not in the list") };
    if r.1.is_empty() { return cx.refuse(No::Undefined, r.2) }
    note(cx, r.2);
    Ok(Out::Done(value(r.1)))
}
pub fn laps(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(u), Some(n)) = (unit::of(&a[0]), a[0].args().first().and_then(Expr::as_rat)) else { return cx.refuse(No::Input, "A length such as 5 km is needed") };
    let lap = if text(&a[1]) == "pool" { 50 } else { 400 };
    let m = &n * &u.factor;
    if m.is_neg() || m.is_zero() { return cx.refuse(No::Input, "The length has to be more than nothing") }
    note(cx, if lap == 50 { "Lengths of a pool of 50 m; in a pool of 25 m twice as many" } else { "On the inner lane of a track of 400 m" });
    let k = &m * &Rat::frac(1, lap);
    if !k.is_int() { note(cx, format!("{} whole {}, and {} m more", k.floor(), if lap == 50 { "lengths" } else { "laps" }, (&m - &Rat::new(&k.floor() * &Int::from(lap), Int::from(1))).to_f64())) }
    Ok(Out::Done(Expr::rat(k)))
}
