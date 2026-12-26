//! Who won what in which year: the World Cups, the great leagues, tennis, Formula One, the Tour de France and more.
use crate::common::{and, count, is_named, named, note, plain, rule, source, text, wikidata, DAY};
use quod_area::{pack, Cx, No, Out, Pack, Say, R};
use quod_expr::Expr;
use std::collections::HashMap;

static CHAMPIONS: Pack = pack!("champions.txt");
const RESULTS: &str = "International football results from 1872 to 2026, https://github.com/martj42/international_results";
/// Year, champion, result, the one who came second, place or whatever else the list has.
type Line = [&'static str; 5];
struct Cup {
    key: &'static str,
    what: &'static str,
    /// Another name, and the one that counts for both.
    same: Vec<(&'static str, &'static str)>,
    lines: Vec<Line>,
}
fn cup(cx: &mut Cx, e: &Expr) -> R<Cup> {
    let key = e.as_str().unwrap_or("");
    let mut l = CHAMPIONS.text().lines().skip_while(|l| l.strip_prefix("= ").and_then(|l| l.split('\t').next()) != Some(key));
    let Some(head) = l.next() else { return cx.refuse(No::Input, "This title is not in the table here") };
    let mut h = head[2..].split('\t').skip(2);
    let (what, same) = (h.next().unwrap_or(""), h.next().unwrap_or(""));
    let lines = l.take_while(|l| !l.starts_with('=')).map(|l| { let mut c = l.split('\t'); std::array::from_fn(|_| c.next().unwrap_or("")) }).collect();
    match key {
        "Formula One" => source(cx, "F1DB", "drivers and their points, season by season, https://github.com/f1db/f1db", "CC BY 4.0"),
        "World Cup" | "Women's World Cup" | "European Championship" | "Copa América" | "Africa Cup of Nations" | "Asian Cup" | "Gold Cup" => source(cx, "Mart Jürisoo", RESULTS, "CC0 1.0"),
        "World Series" => source(cx, "Wikidata and MLB", "winners, December 2026, and the finals on mlb.com/postseason/history", "facts"),
        "Stanley Cup" => source(cx, "Wikidata and NHL", "winners, December 2026, and the finals in the information for the media of 2026", "facts"),
        _ => wikidata(cx, "winners year by year, December 2026"),
    }
    Ok(Cup { key: head[2..].split('\t').next().unwrap_or(""), what, same: same.split('|').filter_map(|p| p.split_once('=')).collect(), lines })
}
impl Cup {
    fn main(&self, n: &'static str) -> &'static str {
        self.same.iter().find(|p| p.0 == n).map_or(n, |p| p.1)
    }
    /// `France beat Brazil 3-0 in the final`: each list has columns of its own, and some have holes. Empty if there is no more to say.
    fn told(&self, l: &Line) -> String {
        let [y, w, s, o, at] = *l;
        let host = if at.is_empty() { String::new() } else { format!(". Host: {at}") };
        match self.key {
            "Super Bowl" => format!("{w} beat {o} {s} in {at}, played at the beginning of {y} for the season of {}", y.parse::<i64>().unwrap_or(1) - 1),
            "English league" | "Bundesliga" | "La Liga" | "Serie A" => format!("{}The year is the one in which the season ended", if o.is_empty() { String::new() } else { format!("{o} came second. ") }),
            "Formula One" => format!("{w} drove for {s}"),
            "World Cup" if y == "1950" => format!("There was no final; {w} won the last and deciding match against {o} {s}{host}"),
            "Copa América" | "Africa Cup of Nations" | "Asian Cup" if o.is_empty() => format!("There was no final: the teams played in one group{host}"),
            _ if o.is_empty() => String::new(),
            "NBA Finals" | "World Series" | "Stanley Cup" => format!("{w} beat {o}{}", if s.is_empty() { " in the finals".into() } else { format!(" by {} games", s.replace('-', " to ")) }),
            "Tour de France" => format!("{o} came second"),
            "Champions League" => format!("{w} beat {o} {s} in the final, {at}").replace(", won on penalties in the final", " in the final and won on penalties"),
            "Copa América" if at == "home and away" => format!("{w} beat {o} in the finals, {s}, home and away"),
            _ if s.is_empty() => format!("{w} beat {o} in the final{host}"),
            _ => format!("{w} beat {o} {s} in the final{host}").replace(", won on penalties in the final", " in the final and won on penalties"),
        }
    }
    fn tell(&self, cx: &mut Cx, l: &Line) {
        let t = self.told(l);
        if !t.is_empty() { note(cx, t) }
    }
    fn last(&self) -> &'static str {
        self.lines.last().map_or("", |l| l[0])
    }
}
pub fn names(f: &mut dyn FnMut(&str)) { crate::common::known('c', f) }
pub fn read(t: &str) -> Option<Expr> {
    let t = plain(t);
    let t = [" final", " finals", " title", " titles", " trophy", " championship", " championships", " tournament", " tournaments"].iter().find_map(|e| t.strip_suffix(e)).filter(|t| named('c', t).is_some()).unwrap_or(&t);
    named('c', t).map(Expr::str)
}
pub fn is(e: &Expr) -> bool {
    is_named('c', e)
}
fn year(cx: &mut Cx, e: &Expr) -> R<String> {
    match e.as_i64() {
        Some(y) if (1800..2200).contains(&y) => Ok(y.to_string()),
        _ => cx.refuse(No::Input, "A year such as 1998 is needed here"),
    }
}
/// The lines of a year; if there are none, the refusal names the years before and after.
fn at(cx: &mut Cx, c: &Cup, e: &Expr) -> R<Vec<Line>> {
    let y = year(cx, e)?;
    let v: Vec<Line> = c.lines.iter().copied().filter(|l| l[0] == y).collect();
    if !v.is_empty() { return Ok(v) }
    let (a, b) = (c.lines.iter().rev().find(|l| l[0] < &y[..]), c.lines.iter().find(|l| l[0] > &y[..]));
    let near = match (a, b) {
        (Some(a), Some(b)) => format!("the one before was {} and the next {}", a[0], b[0]),
        (None, Some(b)) => format!("the first one was {}", b[0]),
        (Some(a), None) => format!("the last one in the table is {}, and the table was made on {DAY}", a[0]),
        _ => String::new(),
    };
    let why = if c.key == "Tour de France" && ("1999"..="2005").contains(&&y[..]) { ". The seven wins of Lance Armstrong were taken away because of doping, and nobody was named in his place" } else { "" };
    cx.refuse(No::Undefined, Say::raw(format!("Nobody won {} in {y}: {near}{why}", c.what)))
}
pub fn champion(cx: &mut Cx, a: &[Expr]) -> R {
    let c = cup(cx, &a[0])?;
    let v = at(cx, &c, &a[1])?;
    for l in &v { c.tell(cx, l) }
    if c.key.ends_with(", men") { note(cx, "This is the singles of men; ask for women to get theirs") }
    if v[0][0] == c.last() { note(cx, format!("As of {DAY}")) }
    let w: Vec<String> = v.iter().map(|l| l[1].into()).collect();
    Ok(Out::Done(Expr::str(and(&w))))
}
pub fn second(cx: &mut Cx, a: &[Expr]) -> R {
    let c = cup(cx, &a[0])?;
    let v = at(cx, &c, &a[1])?;
    if v[0][3].is_empty() {
        let how = c.told(&v[0]);
        return cx.refuse(No::Undefined, Say::raw(if how.starts_with("There was no final") { how } else { format!("{} won {} in {}; the table does not have who came second", v[0][1], c.what, v[0][0]) }));
    }
    for l in &v { c.tell(cx, l) }
    Ok(Out::Done(Expr::str(and(&v.iter().map(|l| l[3].into()).collect::<Vec<_>>()))))
}
pub fn result(cx: &mut Cx, a: &[Expr]) -> R {
    let c = cup(cx, &a[0])?;
    let v = at(cx, &c, &a[1])?;
    if v[0][2].is_empty() || c.key == "Formula One" { return cx.refuse(No::Undefined, Say::raw(format!("The table has no result of a final for {} in {}", c.what, v[0][0]))) }
    c.tell(cx, &v[0]);
    let [_, w, s, o, _] = v[0];
    if s.contains(',') && !s.contains("penalties") { return Ok(Out::Done(Expr::str(format!("{w} against {o}: {s}")))) }
    Ok(Out::Done(Expr::str(format!("{w} {} {o}", s.split(',').next().unwrap_or("").replace(" after extra time", "")))))
}
pub fn host(cx: &mut Cx, a: &[Expr]) -> R {
    let c = cup(cx, &a[0])?;
    let v = at(cx, &c, &a[1])?;
    if v[0][4].is_empty() || matches!(c.key, "Super Bowl" | "Tour de France") { return cx.refuse(No::Undefined, Say::raw(format!("The table has no place for {} in {}", c.what, v[0][0]))) }
    if v[0][4] == "home and away" { return cx.refuse(No::Undefined, Say::raw(format!("{} had no host in {}: the teams played home and away", c.what, v[0][0]))) }
    note(cx, format!("{} won", v[0][1]));
    Ok(Out::Done(Expr::str(v[0][4])))
}
pub fn latest(cx: &mut Cx, a: &[Expr]) -> R {
    let c = cup(cx, &a[0])?;
    let l = c.lines[c.lines.len() - 1];
    c.tell(cx, &l);
    note(cx, format!("The last one in the table, which was made on {DAY}"));
    Ok(Out::Done(Expr::list(vec![rule(l[0], Expr::str(l[1]))])))
}
/// All of them, or those of some years; the newest are the first of a long list.
pub fn all(cx: &mut Cx, a: &[Expr]) -> R {
    let c = cup(cx, &a[0])?;
    let (from, to) = (a[1].as_i64().unwrap_or(0).max(0), a[2].as_i64().unwrap_or(9999));
    if from > to { return cx.refuse(No::Input, "The first year is after the last") }
    let v: Vec<Expr> = c.lines.iter().rev().filter(|l| l[0].parse::<i64>().is_ok_and(|y| (from..=to).contains(&y))).map(|l| rule(l[0], Expr::str(l[1]))).collect();
    if v.is_empty() { return cx.refuse(No::Undefined, Say::raw(format!("Nobody won {} in these years; the table goes from {} to {}", c.what, c.lines[0][0], c.last()))) }
    note(cx, format!("The latest first, as of {DAY}"));
    if matches!(c.key, "English league" | "Bundesliga" | "La Liga" | "Serie A") { note(cx, "The year is the one in which the season ended") }
    if c.key == "Tour de France" { note(cx, "1999 to 2005 have no winner: these titles were taken away because of doping") }
    if c.key == "Serie A" { note(cx, "2005 has no winner, because the title was taken away; that of 2006 was given to the third") }
    Ok(Out::Done(Expr::list(v)))
}
/// Champions by the number of titles, with old names added to the new ones.
fn table(c: &Cup) -> Vec<(&'static str, Vec<&'static str>)> {
    let (mut v, mut at): (Vec<(&str, Vec<&str>)>, HashMap<&str, usize>) = Default::default();
    for l in &c.lines {
        let k = *at.entry(c.main(l[1])).or_insert_with(|| { v.push((c.main(l[1]), vec![])); v.len() - 1 });
        v[k].1.push(l[0]);
    }
    v.sort_by_key(|x| std::cmp::Reverse(x.1.len()));
    v
}
fn joined(cx: &mut Cx, c: &Cup, who: Option<&str>) {
    let v: Vec<String> = c.same.iter().filter(|p| who.is_none_or(|w| w == p.1)).map(|p| format!("{} as {}", p.0, p.1)).collect();
    if !v.is_empty() { note(cx, format!("Counted together: {}", v.join(", "))) }
}
pub fn most(cx: &mut Cx, a: &[Expr]) -> R {
    let c = cup(cx, &a[0])?;
    let v = table(&c);
    let least = v.get(9).map_or(1, |x| x.1.len());
    note(cx, format!("{}, {} times up to {}, as of {DAY}", c.what, c.lines.len(), c.last()));
    joined(cx, &c, None);
    Ok(Out::Done(Expr::list(v.iter().take(15).take_while(|x| x.1.len() >= least).map(|x| rule(x.0, Expr::from(x.1.len() as i64))).collect())))
}
pub fn titles(cx: &mut Cx, a: &[Expr]) -> R {
    let c = cup(cx, &a[0])?;
    let want = plain(text(&a[1]));
    let alias = named('t', &want).filter(|_| c.key.ends_with("Cup") && c.key != "Stanley Cup" || c.key.contains("Championship") || c.key == "Copa América" || c.key.contains("Nations"));
    let want = alias.map_or(want, plain);
    let hit = |n: &str| { let n = plain(n); n == want || n.split(' ').next_back() == Some(&want[..]) || n.starts_with(&format!("{want} ")) };
    let all = table(&c);
    let mut found: Vec<_> = all.iter().filter(|x| plain(x.0) == want).collect();
    if found.is_empty() { found = all.iter().filter(|x| hit(x.0) || c.same.iter().any(|p| p.1 == x.0 && hit(p.0))).collect() }
    match found[..] {
        [] => cx.refuse(No::Undefined, Say::raw(format!("\"{}\" is not among the {} winners of {} up to {}", text(&a[1]), all.len(), c.what, c.last()))),
        [(n, y)] => {
            joined(cx, &c, Some(n));
            if y.len() > 15 && c.key.ends_with("league") { note(cx, "The year is the one in which the season ended") }
            note(cx, format!("{n}, {}, as of {DAY}", c.what));
            Ok(Out::Done(Expr::list(vec![rule("titles", Expr::from(y.len() as i64)), rule("years", Expr::str(and(&y.iter().map(|y| y.to_string()).collect::<Vec<_>>())))])))
        }
        _ => {
            note(cx, "Several winners have this name");
            Ok(Out::Done(Expr::list(found.iter().map(|(n, y)| rule(*n, Expr::str(format!("{}: {}", count(y.len(), "title"), y.join(", "))))).collect())))
        }
    }
}
/// Goals: `T` for the best of one World Cup, `A` for the most in all of them.
fn goals(sort: &'static str) -> impl Iterator<Item = [&'static str; 4]> {
    CHAMPIONS.text().lines().skip_while(|l| *l != "= scorers").filter_map(move |l| l.strip_prefix(sort)?.strip_prefix('\t')?.split('\t').collect::<Vec<_>>().try_into().ok())
}
pub fn scorer(cx: &mut Cx, a: &[Expr]) -> R {
    let y = year(cx, &a[0])?;
    let v: Vec<_> = goals("T").filter(|g| g[0] == y).collect();
    if v.is_empty() { return cx.refuse(No::Undefined, Say::raw(format!("There was no football World Cup of men in {y}"))) }
    source(cx, "Mart Jürisoo", RESULTS, "CC0 1.0");
    note(cx, if v.len() > 1 { "Players with the same number of goals; assists can decide who gets the Golden Boot" } else { "Goals of the final tournament, without shoot-outs" });
    Ok(Out::Done(Expr::list(v.iter().map(|g| rule(g[1], Expr::str(format!("{} goals for {}", g[3], g[2])))).collect())))
}
pub fn scorers(cx: &mut Cx, _: &[Expr]) -> R {
    source(cx, "Mart Jürisoo", RESULTS, "CC0 1.0");
    note(cx, format!("World Cups of men, without qualification, as of {DAY}. The years are those in which the player scored"));
    Ok(Out::Done(Expr::list(goals("A").take(12).map(|g| rule(g[1], Expr::str(format!("{} goals for {}, {}", g[3], g[2], g[0])))).collect())))
}
