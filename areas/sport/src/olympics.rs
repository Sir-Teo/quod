//! Olympic Games: medals of every country at all Games, places and dates.
use crate::common::{named, note, plain, rule, text, wikipedia, DAY};
use quod_area::{pack, Cx, No, Out, Pack, Say, R};
use quod_expr::Expr;

static GAMES: Pack = pack!("games.txt");
/// The Games by year, as they are recognised in a question: city, other names of it, and the season.
const NAMES: &[(i64, &str, bool)] = &[
    (1896, "athens", true), (1900, "paris", true), (1904, "st louis", true), (1908, "london", true), (1912, "stockholm", true), (1920, "antwerp", true), (1924, "paris", true), (1928, "amsterdam", true), (1932, "los angeles", true), (1936, "berlin", true), (1948, "london", true), (1952, "helsinki", true), (1956, "melbourne", true), (1960, "rome", true), (1964, "tokyo", true), (1968, "mexico city", true), (1972, "munich", true), (1976, "montreal", true), (1980, "moscow", true), (1984, "los angeles", true), (1988, "seoul", true), (1992, "barcelona", true), (1996, "atlanta", true), (2000, "sydney", true), (2004, "athens", true), (2008, "beijing", true), (2012, "london", true), (2016, "rio", true), (2020, "tokyo", true), (2024, "paris", true), (2028, "los angeles", true), (2032, "brisbane", true),
    (1924, "chamonix", false), (1928, "st moritz", false), (1932, "lake placid", false), (1936, "garmisch", false), (1948, "st moritz", false), (1952, "oslo", false), (1956, "cortina", false), (1960, "squaw valley", false), (1964, "innsbruck", false), (1968, "grenoble", false), (1972, "sapporo", false), (1976, "innsbruck", false), (1980, "lake placid", false), (1984, "sarajevo", false), (1988, "calgary", false), (1992, "albertville", false), (1994, "lillehammer", false), (1998, "nagano", false), (2002, "salt lake city", false), (2006, "turin", false), (2010, "vancouver", false), (2014, "sochi", false), (2018, "pyeongchang", false), (2022, "beijing", false), (2026, "milan", false), (2030, "french alps", false), (2034, "utah", false),
];
fn season(summer: bool) -> &'static str {
    if summer { "summer" } else { "winter" }
}
/// `2016`, `rio 2016`, `the winter olympics of 1984`, `sochi`: year and season. Where both were in one year and none is
/// named, the summer Games are meant. A city that had them twice needs its year.
pub fn read(t: &str) -> Option<Expr> {
    let t = plain(t);
    let mut want = (None, None);
    let mut city = vec![];
    for w in t.split(' ') {
        match w {
            "olympics" | "olympic" | "games" | "of" | "in" | "the" | "de" | "janeiro" | "olympiad" => {}
            "summer" => want.1 = Some(true),
            "winter" => want.1 = Some(false),
            w if w.parse::<i64>().is_ok_and(|y| (1890..2100).contains(&y)) => want.0 = w.parse::<i64>().ok(),
            w => city.push(w),
        }
    }
    let city = city.join(" ");
    if want.0.is_none() && (city.is_empty() || !t.contains("olympic") && !t.contains("games")) { return None }
    let v: Vec<_> = NAMES.iter().filter(|(y, c, s)| want.0.is_none_or(|w| w == *y) && want.1.is_none_or(|w| w == *s) && (city.is_empty() || city == *c || matches!((&city[..], *c), ("torino", "turin") | ("st moritz", "st moritz") | ("garmisch partenkirchen", "garmisch") | ("milano cortina" | "milan cortina", "milan") | ("cortina dampezzo", "cortina") | ("saint louis", "st louis") | ("mexico", "mexico city") | ("salt lake", "salt lake city")))).collect();
    let g = if want.0.is_some() || v.len() == 1 { v.first()? } else { return None };
    Some(Expr::list(vec![Expr::from(g.0), Expr::str(season(g.2))]))
}
pub fn is(e: &Expr) -> bool {
    matches!(e.args_of("List"), Some([y, s]) if NAMES.iter().any(|(n, _, b)| y.as_i64() == Some(*n) && s.as_str() == Some(season(*b))))
}
pub fn said(e: &Expr) -> String {
    let a = e.args();
    let y = a[0].as_i64().unwrap_or(0);
    let city = NAMES.iter().find(|g| g.0 == y && Some(season(g.2)) == a[1].as_str()).map_or("", |g| g.1);
    format!("{} {} {}", city, y, a[1].as_str().unwrap_or(""))
}
fn key(e: &Expr) -> (i64, &str) {
    (e.args()[0].as_i64().unwrap_or(0), e.args()[1].as_str().unwrap_or(""))
}
/// City, country, dates, people who took part.
fn game(e: &Expr) -> [&'static str; 4] {
    let (y, s) = key(e);
    GAMES.text().lines().filter_map(|l| l.strip_prefix("G\t")?.split('\t').collect::<Vec<_>>().try_into().ok()).find(|g: &[&str; 6]| g[0] == s && g[1].parse() == Ok(y)).map_or([""; 4], |g| [g[2], g[3], g[4], g[5]])
}
type Medals = [i64; 3];
fn row(r: &'static str) -> Option<(&'static str, Medals)> {
    let (n, v) = r.split_once(':')?;
    let v: Vec<i64> = v.split(',').filter_map(|x| x.parse().ok()).collect();
    Some((n, v.try_into().ok()?))
}
fn tables() -> impl Iterator<Item = (&'static str, i64, &'static str)> {
    GAMES.text().lines().filter_map(|l| { let mut c = l.strip_prefix("M\t")?.split('\t'); Some((c.next()?, c.next()?.parse().ok()?, c.next()?)) })
}
fn medals(cx: &mut Cx, e: &Expr) -> R<Vec<(&'static str, Medals)>> {
    let (y, s) = key(e);
    let Some(t) = tables().find(|t| t.0 == s && t.1 == y) else { return cx.refuse(No::Undefined, Say::raw(format!("The {s} Games of {y} had not taken place when the table was made on {DAY}"))) };
    wikipedia(cx, "medal tables of all Olympic Games, December 2026");
    Ok(t.2.split(';').filter_map(row).collect())
}
fn told([g, s, b]: Medals) -> String {
    format!("{g} gold, {s} silver, {b} bronze, {} in all", g + s + b)
}
/// What everybody has to know who compares such numbers.
fn limits(cx: &mut Cx, e: &Expr) {
    let (y, s) = key(e);
    note(cx, format!("As of {DAY}: medals are taken away and given to others for years, mostly because of doping"));
    if s == "summer" && (1912..=1948).contains(&y) { note(cx, "At the Games from 1912 to 1948 there were also medals for art. The International Olympic Committee counts them again since 2021, and some lists leave them out") }
    if s == "summer" && NAMES.iter().any(|g| g.0 == y && !g.2) { note(cx, format!("These are the summer Games; there were also winter Games in {y}")) }
    if s == "summer" && y < 1908 { note(cx, "Not everybody agrees which events of the first Games were Olympic") }
}
pub fn table(cx: &mut Cx, a: &[Expr]) -> R {
    let v = medals(cx, &a[0])?;
    let g = game(&a[0]);
    note(cx, format!("{}, {}: the first {} of {} with a medal, by gold, then silver, then bronze", g[0], g[2], v.len().min(12), v.len()));
    limits(cx, &a[0]);
    Ok(Out::Done(Expr::list(v.iter().take(12).map(|(n, m)| rule(*n, Expr::str(told(*m)))).collect())))
}
pub fn most(cx: &mut Cx, a: &[Expr]) -> R {
    let v = medals(cx, &a[0])?;
    let best = v.iter().max_by_key(|x| x.1.iter().sum::<i64>()).map_or(v[0], |x| *x);
    limits(cx, &a[0]);
    if best.0 != v[0].0 { return Ok(Out::Done(Expr::list(vec![rule("most gold medals", Expr::str(format!("{}: {}", v[0].0, told(v[0].1)))), rule("most medals in all", Expr::str(format!("{}: {}", best.0, told(best.1))))]))) }
    note(cx, format!("{}, the most gold medals and the most in all", told(best.1)));
    Ok(Out::Done(Expr::str(best.0)))
}
pub fn read_nation(t: &str) -> Option<Expr> {
    named('m', t).or_else(|| named('t', t)).map(|n| Expr::str(if n == "German DR" { "East Germany" } else { n }))
}
pub fn is_nation(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| read_nation(t).is_some_and(|n| n == *e))
}
pub fn of(cx: &mut Cx, a: &[Expr]) -> R {
    let v = medals(cx, &a[1])?;
    let who = text(&a[0]);
    let g = game(&a[1]);
    let Some(k) = v.iter().position(|x| x.0 == who) else {
        // The team had another name that year
        let near: Vec<&str> = v.iter().map(|x| x.0).filter(|n| (who == "Russia" && (n.contains("Russia") || matches!(*n, "ROC" | "Soviet Union" | "Unified Team"))) || (who == "Germany" && n.contains("German")) || (who == "Taiwan" && *n == "Chinese Taipei")).collect();
        return if near.is_empty() { cx.refuse(No::Undefined, Say::raw(format!("{who} is not in the medal table of {} {}: no medal, no team, or another name of the team at that time", g[0], key(&a[1]).0))) } else { cx.refuse(No::Undefined, Say::raw(format!("There was no team with the name {who} at {} {}, but {}", g[0], key(&a[1]).0, near.join(" and ")))) };
    };
    let m = v[k].1;
    limits(cx, &a[1]);
    let place = 1 + v.iter().filter(|x| x.1 > m).count();
    let r = |n: &str, k: i64| rule(n, Expr::from(k));
    Ok(Out::Done(Expr::list(vec![r("gold", m[0]), r("silver", m[1]), r("bronze", m[2]), r("in all", m.iter().sum()), r("place by gold", place as i64)])))
}
/// All Games added up under the name of the team.
fn sums() -> Vec<(&'static str, [Medals; 2], [usize; 2])> {
    let mut v: Vec<(&str, [Medals; 2], [usize; 2])> = vec![];
    for (s, _, t) in tables() {
        let k = (s == "winter") as usize;
        for (n, m) in t.split(';').filter_map(row) {
            let at = v.iter().position(|x| x.0 == n).unwrap_or_else(|| { v.push((n, Default::default(), [0; 2])); v.len() - 1 });
            for i in 0..3 { v[at].1[k][i] += m[i] }
            v[at].2[k] += 1;
        }
    }
    v
}
const TOGETHER: &str = "Every team by the name that it had: the Soviet Union, East and West Germany and others stand by themselves";
pub fn ever(cx: &mut Cx, a: &[Expr]) -> R {
    let who = text(&a[0]);
    let Some((_, m, n)) = sums().into_iter().find(|x| x.0 == who) else { return cx.refuse(No::Undefined, Say::raw(format!("No team with the name {who} has won a medal at the Olympic Games up to 2026"))) };
    wikipedia(cx, "medal tables of all Olympic Games, December 2026, added up");
    let mut v = vec![];
    for k in [0, 1] {
        if n[k] > 0 { v.push(rule(season(k == 0), Expr::str(format!("{}, at {} Games", told(m[k]), n[k])))) }
    }
    if n[0] * n[1] > 0 { v.push(rule("both", Expr::str(told([0, 1, 2].map(|i| m[0][i] + m[1][i]))))) }
    note(cx, format!("As of {DAY}. {TOGETHER}"));
    note(cx, "The medals for art from 1912 to 1948 are counted, as the International Olympic Committee does since 2021");
    Ok(Out::Done(Expr::list(v)))
}
pub fn record(cx: &mut Cx, a: &[Expr]) -> R {
    let want = text(&a[0]);
    let at = |x: &(&str, [Medals; 2], [usize; 2])| match want { "summer" => x.1[0], "winter" => x.1[1], _ => [0, 1, 2].map(|i| x.1[0][i] + x.1[1][i]) };
    let mut v = sums();
    v.sort_by_key(|x| std::cmp::Reverse(at(x)));
    wikipedia(cx, "medal tables of all Olympic Games, December 2026, added up");
    note(cx, format!("{} Games up to 2026, by gold. {TOGETHER}", match want { "summer" => "Summer", "winter" => "Winter", _ => "Summer and winter" }));
    note(cx, "The medals for art from 1912 to 1948 are counted, as the International Olympic Committee does since 2021");
    Ok(Out::Done(Expr::list(v.iter().take(10).map(|x| rule(x.0, Expr::str(told(at(x))))).collect())))
}
pub fn read_season(t: &str) -> Option<Expr> {
    let t = plain(t);
    ["summer", "winter", "all"].into_iter().find(|w| t.split(' ').any(|x| x == *w)).map(Expr::str)
}
pub fn is_season(e: &Expr) -> bool {
    matches!(e.as_str(), Some("summer" | "winter" | "all"))
}
pub fn place(cx: &mut Cx, a: &[Expr]) -> R {
    let g = game(&a[0]);
    wikipedia(cx, "lists of the summer and winter Olympic Games, December 2026");
    note(cx, g[2]);
    if key(&a[0]).0 == 1956 && key(&a[0]).1 == "summer" { note(cx, "The riders were in Stockholm in June, because horses could not enter Australia without a long quarantine") }
    Ok(Out::Done(Expr::str(format!("{}, {}", g[0], g[1]))))
}
pub fn card(cx: &mut Cx, a: &[Expr]) -> R {
    let g = game(&a[0]);
    wikipedia(cx, "lists of the summer and winter Olympic Games, December 2026");
    let mut v = vec![rule("city", Expr::str(g[0])), rule("country", Expr::str(g[1])), rule("dates", Expr::str(g[2]))];
    if let Ok(n) = g[3].parse::<i64>() { v.push(rule("people who took part", Expr::from(n))) }
    if let Some(t) = { let (y, s) = key(&a[0]); tables().find(|t| t.0 == s && t.1 == y) } {
        if let Some((n, m)) = t.2.split(';').next().and_then(row) { v.push(rule("most gold medals", Expr::str(format!("{n}: {}", told(m))))) }
    }
    if key(&a[0]).0 == 2020 { note(cx, "Put off by a year because of the pandemic; the name stayed 2020") }
    if key(&a[0]).0 > 2026 { note(cx, format!("Planned, as of {DAY}")) }
    Ok(Out::Done(Expr::list(v)))
}
/// The next Games after a day.
pub fn next(cx: &mut Cx, a: &[Expr]) -> R {
    let d = cx.value(&a[1])?;
    let Some(y) = d.args().first().and_then(|l| if l.is_list() { l.at(0) } else { Some(l.clone()) }).and_then(|y| y.as_i64()) else { return cx.refuse(No::Input, "This is not a day") };
    let m = d.args()[0].at(1).and_then(|m| m.as_i64()).unwrap_or(1);
    // In the year itself they count as long as their month has not come: February in winter, July in summer
    let mut v: Vec<_> = NAMES.iter().filter(|g| (text(&a[0]) == "all" || season(g.2) == text(&a[0])) && (g.0 > y || g.0 == y && m < if g.2 { 7 } else { 2 })).collect();
    v.sort_by_key(|g| g.0);
    let Some(g) = v.first() else { return cx.refuse(No::Undefined, "The list here ends with the Games of 2034") };
    card(cx, &[Expr::list(vec![Expr::from(g.0), Expr::str(season(g.2))])])
}
