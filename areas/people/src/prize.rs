//! Nobel prizes, Fields Medals, Abel Prizes and Turing Awards.
use crate::table::{get, at, cite, person, rule, when};
use quod_area::{fold, pack, Cx, No, Out, Pack, Say, R};
use quod_expr::Expr;
use std::sync::OnceLock;

static PRIZES: Pack = pack!("prizes.txt");
const NOBEL: &str = "Nobel Prize Outreach, api.nobelprize.org, version 2.1, December 2026";

pub struct Win {
    pub prize: &'static str,
    pub year: i64,
    /// Empty if the prize was not awarded.
    pub who: &'static str,
    person: bool,
    woman: bool,
    part: &'static str,
    why: &'static str,
}
fn wins() -> &'static [Win] {
    static ALL: OnceLock<Vec<Win>> = OnceLock::new();
    ALL.get_or_init(|| PRIZES.text().lines().filter_map(|l| match l.split('\t').collect::<Vec<&'static str>>()[..] {
        [prize, year, who, part, why] => Some(Win { prize, year: year.parse().ok()?, who: who.trim_start_matches('='), person: !who.starts_with('=') && !who.is_empty(), woman: part.ends_with(" f"), part: part.trim_end_matches(" f"), why }),
        _ => None,
    }).collect())
}
pub fn of(who: &str) -> impl Iterator<Item = &'static Win> + '_ {
    wins().iter().filter(move |w| w.who == who && w.person)
}
const FIELDS: [(&str, &str, i64); 6] = [("physics", "Nobel Prize in Physics", 1901), ("chemistry", "Nobel Prize in Chemistry", 1901), ("medicine", "Nobel Prize in Physiology or Medicine", 1901), ("literature", "Nobel Prize in Literature", 1901), ("peace", "Nobel Peace Prize", 1901), ("economics", "Prize in Economic Sciences in Memory of Alfred Nobel", 1969)];
const OTHERS: [(&str, i64); 3] = [("Fields Medal", 1936), ("Abel Prize", 2003), ("Turing Award", 1966)];
/// Subjects that people ask for and that have no Nobel prize.
const NONE: [&str; 13] = ["mathematics", "maths", "math", "computer science", "computing", "biology", "engineering", "music", "art", "history", "philosophy", "geography", "astronomy"];
pub fn title(prize: &str) -> &str {
    prize.strip_prefix("Nobel ").and_then(|f| FIELDS.iter().find(|x| x.0 == f)).map_or(prize, |x| x.1)
}
/// `nobel prize in physics`, `physics nobel prize`, `nobel peace prize winners`, `fields medal`; `nobel prize` stands for all six.
pub fn read(t: &str) -> Option<Expr> {
    let t = fold(t);
    let t = t.trim().trim_end_matches('?').trim().trim_start_matches("the ");
    let t = ["winners", "winner", "laureates", "laureate", "medalists", "medallists", "medalist"].iter().find_map(|w| t.strip_suffix(w)).unwrap_or(t).trim();
    for (p, _) in OTHERS {
        let p1 = p.to_lowercase();
        if t == p1 || t.strip_suffix('s') == Some(&p1) || p1.split_once(' ').is_some_and(|(a, _)| t == a && t != "fields" && t != "abel" && t != "turing") { return Some(Expr::str(p)) }
    }
    let w: Vec<&str> = t.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    if !w.iter().any(|w| *w == "nobel" || *w == "nobels") { return None }
    let mut field = None;
    for x in w {
        let f = match x {
            "nobel" | "nobels" | "prize" | "prizes" | "in" | "for" | "of" | "the" | "or" | "sciences" | "science" => continue,
            "physics" => "physics",
            "chemistry" => "chemistry",
            "medicine" | "physiology" => "medicine",
            "literature" => "literature",
            "peace" => "peace",
            "economics" | "economic" | "economy" => "economics",
            _ => return None,
        };
        if field.is_some_and(|x| x != f) { return None }
        field = Some(f);
    }
    Some(Expr::str(field.map_or(String::from("Nobel"), |f| format!("Nobel {f}"))))
}
pub fn is(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| t == "Nobel" || OTHERS.iter().any(|o| o.0 == t) || t.strip_prefix("Nobel ").is_some_and(|f| FIELDS.iter().any(|x| x.0 == f)))
}
pub fn said(e: &Expr) -> String {
    e.as_str().map_or(String::new(), |t| if t == "Nobel" { "Nobel Prize".into() } else { title(t).into() })
}
fn fits(p: &str, w: &Win) -> bool {
    w.prize == p || p == "Nobel" && w.prize.starts_with("Nobel ")
}
fn source(cx: &mut Cx, p: &str) {
    cite(cx, if p.starts_with("Nobel") { NOBEL } else { "Wikidata, December 2026" });
    if p == "Nobel economics" { cx.note("This prize was founded by the Swedish central bank in 1968. It is awarded with the Nobel prizes, but it is not one of those in the will of Alfred Nobel") }
}
fn named(e: &Expr) -> &str {
    e.as_str().unwrap_or("Nobel")
}
pub fn winners(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, y) = (named(&a[0]).to_string(), get(&a[1]).y);
    let asked = y != 0;
    let newest = wins().iter().filter(|w| fits(&p, w)).map(|w| w.year).max().unwrap_or(0);
    let y = if asked { y } else { newest };
    if !asked { cx.note(Say::raw(format!("The latest in the list, which was made in December 2026: {newest}"))) }
    let v: Vec<_> = wins().iter().filter(|w| fits(&p, w) && w.year == y).collect();
    source(cx, &p);
    if v.is_empty() {
        let first = FIELDS.iter().find(|f| p.ends_with(f.0)).map(|f| f.2).or(OTHERS.iter().find(|o| o.0 == p).map(|o| o.1)).unwrap_or(1901);
        let every = match p.as_str() { "Fields Medal" => ". It is awarded every four years", _ => "" };
        return cx.refuse(No::Undefined, Say::raw(if y < first { format!("This prize was first awarded in {first}") } else if y > newest { format!("The list ends with {newest}: it was made in December 2026") } else { format!("Nobody got this prize in {y}{every}") }));
    }
    if v.iter().all(|w| w.who.is_empty()) { return Ok(Out::Done(Expr::str(format!("not awarded in {y}")))) }
    if v.iter().any(|w| w.who.is_empty()) { cx.note("In some of the subjects the prize was not awarded that year") }
    let many = p == "Nobel";
    Ok(Out::Done(Expr::list(v.into_iter().filter(|w| !w.who.is_empty()).map(|w| {
        let share = match w.part { "" | "1" => String::new(), s => format!(" ({s} of the prize)") };
        let who = if many { format!("{}: {}", w.prize.trim_start_matches("Nobel "), w.who) } else { w.who.into() };
        rule(who, Expr::str(if w.why.is_empty() { w.year.to_string() } else { format!("{}{share}", w.why) }))
    }).collect())))
}
pub fn read_field(t: &str) -> Option<Expr> {
    let t = fold(t);
    let t = t.trim().trim_start_matches("in ").trim_start_matches("the ");
    if t == "all" || t == "all subjects" { return Some(Expr::str("all")) }
    if let Some(s) = NONE.iter().find(|n| **n == t) { return Some(Expr::str(*s)) }
    read(&format!("nobel prize in {t}")).filter(|_| !t.contains("nobel")).and_then(|e| e.as_str().and_then(|x| x.strip_prefix("Nobel ")).map(Expr::str))
}
pub fn said_field(e: &Expr) -> String {
    e.as_str().map_or(String::new(), |t| if t == "all" { "in all subjects".into() } else { format!("in {t}") })
}
pub fn is_field(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| t == "all" || NONE.contains(&t) || FIELDS.iter().any(|f| f.0 == t))
}
pub fn nobel(cx: &mut Cx, a: &[Expr]) -> R {
    if let Some(s) = a[0].as_str().filter(|s| NONE.contains(s)) {
        return cx.refuse(No::Undefined, Say::raw(format!("There is no Nobel Prize in {s}{}", match s { "computer science" | "computing" => ". The best known prize for it is the Turing Award", s if s.starts_with("math") => ". The best known prizes for it are the Fields Medal and the Abel Prize", _ => "" })));
    }
    let p = match a[0].as_str() { Some("all") | None => String::from("Nobel"), Some(f) => format!("Nobel {f}") };
    winners(cx, &[Expr::str(p), a[1].clone()])
}
pub fn won_by(cx: &mut Cx, a: &[Expr]) -> R {
    let p = person(cx, &a[0])?;
    let v: Vec<_> = of(p.key).collect();
    if v.is_empty() { return cx.refuse(No::Undefined, Say::raw(format!("{} is not among the winners of a Nobel prize, a Fields Medal, an Abel Prize or a Turing Award up to 2026. Other prizes are not here", p.key))) }
    for w in &v { source(cx, w.prize) }
    Ok(Out::Done(Expr::list(v.into_iter().map(|w| rule(format!("{}, {}", title(w.prize), w.year), Expr::str(if w.why.is_empty() { "winner" } else { w.why }))).collect())))
}
fn line(w: &Win) -> Expr {
    rule(w.who, Expr::str(if w.prize.starts_with("Nobel") { format!("{} {}", w.prize.trim_start_matches("Nobel "), w.year) } else { w.year.to_string() }))
}
/// All winners, the latest first.
pub fn list(cx: &mut Cx, a: &[Expr]) -> R {
    let p = named(&a[0]).to_string();
    let mut v: Vec<_> = wins().iter().filter(|w| fits(&p, w) && !w.who.is_empty()).collect();
    v.sort_by_key(|w| -w.year);
    source(cx, &p);
    let all = v.len();
    v.truncate(150);
    if v.len() < all { cx.note(Say::raw(format!("The latest {} of {all}. Ask for a year to see an earlier one", v.len()))) }
    Ok(Out::Done(Expr::list(v.into_iter().map(line).collect())))
}
pub fn women(cx: &mut Cx, a: &[Expr]) -> R {
    let p = named(&a[0]).to_string();
    if !p.starts_with("Nobel") { return cx.refuse(No::Unsupported, "Whether a winner is a woman is only in the list of the Nobel prizes") }
    let mut v: Vec<_> = wins().iter().filter(|w| fits(&p, w) && w.woman).collect();
    v.sort_by_key(|w| w.year);
    let people = wins().iter().filter(|w| fits(&p, w) && w.person).count();
    source(cx, &p);
    cx.note(Say::raw(format!("{} of {people} awards to persons, up to 2026. The first woman stands first", v.len())));
    Ok(Out::Done(Expr::list(v.into_iter().map(line).collect())))
}
pub fn how_many(cx: &mut Cx, a: &[Expr]) -> R {
    let p = named(&a[0]).to_string();
    let v: Vec<_> = wins().iter().filter(|w| fits(&p, w) && !w.who.is_empty()).collect();
    let mut who: Vec<_> = v.iter().map(|w| w.who).collect();
    let mut times: Vec<_> = v.iter().map(|w| (w.prize, w.year)).collect();
    for x in [&mut who] { x.sort_unstable(); x.dedup() }
    times.sort_unstable();
    times.dedup();
    source(cx, &p);
    let mut out = vec![rule("times that it was awarded, up to 2026", (times.len() as i64).into()), rule("different winners", (who.len() as i64).into())];
    if p.starts_with("Nobel") { out.push(rule("awards to women", (v.iter().filter(|w| w.woman).count() as i64).into())); out.push(rule("awards to organisations", (v.iter().filter(|w| !w.person).count() as i64).into())) }
    Ok(Out::Done(Expr::list(out)))
}
/// Whoever got one of the Nobel prizes more than once.
pub fn twice(cx: &mut Cx, _: &[Expr]) -> R {
    source(cx, "Nobel");
    let v: Vec<_> = wins().iter().filter(|w| w.prize.starts_with("Nobel") && !w.who.is_empty()).collect();
    let mut seen: Vec<&str> = vec![];
    let mut out = vec![];
    for w in &v {
        let mine: Vec<_> = v.iter().filter(|x| x.who == w.who).map(|x| format!("{} {}", x.prize.trim_start_matches("Nobel "), x.year)).collect();
        if mine.len() > 1 && !seen.contains(&w.who) { seen.push(w.who); out.push(rule(w.who, Expr::str(mine.join(", ")))) }
    }
    Ok(Out::Done(Expr::list(out)))
}
/// By full years at the end of the year of the award, because the day of the award differs.
fn by_age(cx: &mut Cx, a: &[Expr], young: bool) -> R {
    let p = named(&a[0]).to_string();
    let mut v: Vec<_> = wins().iter().filter(|w| fits(&p, w) && w.person).filter_map(|w| Some((w.year - when(at(w.who)?.born).filter(|b| !b.2)?.0.y, w))).collect();
    v.sort_by_key(|x| if young { x.0 } else { -x.0 });
    source(cx, &p);
    cx.note("The age is the one reached in the year of the award");
    v.truncate(5);
    Ok(Out::Done(Expr::list(v.into_iter().map(|(n, w)| rule(format!("{}, {} {}", w.who, title(w.prize), w.year), n.into())).collect())))
}
pub fn youngest(cx: &mut Cx, a: &[Expr]) -> R {
    by_age(cx, a, true)
}
pub fn oldest(cx: &mut Cx, a: &[Expr]) -> R {
    by_age(cx, a, false)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_lists_are_whole() {
        for (f, _, first) in FIELDS {
            let p = format!("Nobel {f}");
            let mut y: Vec<_> = wins().iter().filter(|w| w.prize == p).map(|w| w.year).collect();
            y.dedup();
            assert_eq!(y, (first..=2026).collect::<Vec<_>>(), "{p}");
        }
        assert!(wins().iter().all(|w| !w.person || at(w.who).is_some()));
        let n = |p: &str| wins().iter().filter(|w| w.prize == p).count();
        assert_eq!((n("Fields Medal"), n("Turing Award"), n("Abel Prize")), (68, 81, 29));
    }
    #[test]
    fn as_people_call_them() {
        for (t, k) in [("nobel prize in physics", "Nobel physics"), ("physics nobel prize", "Nobel physics"), ("the nobel peace prize", "Nobel peace"), ("nobel prizes", "Nobel"), ("Fields medal winners", "Fields Medal"), ("nobel prize for medicine", "Nobel medicine")] {
            assert_eq!(read(t).unwrap().as_str(), Some(k), "{t}");
        }
        assert!(read("nobel gas").is_none() && read("prize").is_none() && read("nobel prize in mathematics").is_none());
    }
}
