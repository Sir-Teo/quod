//! Who held an office, and when.
use crate::table::{alike, at, cite, count, get, on, only_year, person, rule, said_span, show, span, when, wikidata, years, When, MADE};
use quod_area::{fold, pack, Cx, No, Out, Pack, Say, R};
use quod_expr::Expr;
use std::sync::OnceLock;

static TERMS: Pack = pack!("offices.txt");

pub struct Term {
    pub office: &'static str,
    pub who: &'static str,
    pub from: &'static str,
    pub to: &'static str,
}
impl Term {
    pub fn time(&self) -> String {
        if self.to.is_empty() { format!("since {}", self.from) } else if self.from == self.to { self.from.into() } else { format!("{} to {}", self.from, self.to) }
    }
    /// Days from the first to the last.
    fn long(&self, end: When) -> i64 {
        when(self.from).map_or(0, |s| count(when(self.to).map_or(end, |x| x.0)) - count(s.0))
    }
}
fn terms() -> &'static [Term] {
    static ALL: OnceLock<Vec<Term>> = OnceLock::new();
    ALL.get_or_init(|| TERMS.text().lines().filter_map(|l| match l.split('\t').collect::<Vec<&'static str>>()[..] {
        [office, who, from, to] => Some(Term { office, who, from, to }),
        _ => None,
    }).collect())
}
pub fn of(who: &str) -> impl Iterator<Item = &'static Term> + '_ {
    terms().iter().filter(move |t| t.who == who)
}

/// What was settled when the list was made and begins later. A term of the past has been, this one was only decided.
static COMING: &[(Term, &str)] = &[(
    Term { office: UN, who: "Catherine Pollard", from: "1 January 2027", to: "28 February 2027" },
    "Catherine Pollard of Guyana leads as caretaker from 1 January to 28 February 2027: the General Assembly appointed her on 23 December 2026, because no successor of António Guterres had been chosen",
)];
/// The last day of a term that ends by law within a year of the list.
const ENDS: &[(&str, &str)] = &[("president of Germany", "18 March 2027"), ("president of France", "13 May 2027"), ("president of India", "24 July 2027"), ("president of Argentina", "9 December 2027")];
const UN: &str = "secretary-general of the United Nations";
fn coming(o: &Office) -> Option<&'static (Term, &'static str)> {
    COMING.iter().find(|c| c.0.office == o.key)
}

/// Offices as they are called, with the names of the country and its adjective. In the table are the terms of each since the
/// year; "whole" says that the office began with the first of them.
struct Office {
    key: &'static str,
    roles: &'static str,
    lands: &'static str,
    since: &'static str,
    whole: bool,
}
const fn o(key: &'static str, roles: &'static str, lands: &'static str, since: &'static str, whole: bool) -> Office {
    Office { key, roles, lands, since, whole }
}
const US: &str = "united states|united states of america|us|usa|u.s.|u.s.a.|america|american|states";
const UK: &str = "united kingdom|uk|great britain|britain|england|british|english|u.k.";
const PM: &str = "prime minister|pm|premier";
const PRES: &str = "president";
const KING: &str = "monarch|king|queen|king or queen|king and queen|ruler|sovereign";
const OFFICES: &[Office] = &[
    o("president of the United States", "president", US, "1789", true),
    o("vice president of the United States", "vice president|vice-president|vp", US, "1789", true),
    o("prime minister of the United Kingdom", PM, UK, "1721", true),
    o("monarch of England and the United Kingdom", KING, "united kingdom|uk|great britain|britain|england|british|english|england and the united kingdom", "1066", false),
    o("president of France", PRES, "france|french|french republic", "1871", false),
    o("prime minister of France", PM, "france|french", "1959", false),
    o("chancellor of Germany", "chancellor|federal chancellor", "germany|german|west germany|federal republic of germany", "1949, the beginning of the Federal Republic", true),
    o("president of Germany", "president|federal president", "germany|german|federal republic of germany", "1949, the beginning of the Federal Republic", true),
    o("pope", "pope|bishop of rome|head of the catholic church", "", "1592", false),
    o("Roman emperor", "emperor|caesar", "rome|roman|roman empire", "27 BC, up to the year 235", true),
    o("prime minister of Canada", PM, "canada|canadian", "1867", true),
    o("prime minister of Australia", PM, "australia|australian", "1901", true),
    o("prime minister of New Zealand", PM, "new zealand|nz", "1935", false),
    o("prime minister of India", PM, "india|indian", "1947", true),
    o("president of India", PRES, "india|indian", "1950", true),
    o("prime minister of Italy", PM, "italy|italian", "1946, the beginning of the republic", false),
    o("president of Italy", PRES, "italy|italian", "1948", true),
    o("prime minister of Japan", PM, "japan|japanese", "1945", false),
    o("emperor of Japan", "emperor", "japan|japanese", "1867", false),
    o("president of Russia", PRES, "russia|russian|russian federation", "1991", true),
    o("leader of the Soviet Union", "leader|general secretary|ruler|head", "soviet union|ussr|soviet|u.s.s.r.", "1922, as heads of the Communist Party", false),
    o("Taoiseach of Ireland", "taoiseach|prime minister", "ireland|irish", "1937", true),
    o("president of Ireland", PRES, "ireland|irish", "1938", true),
    o("secretary-general of the United Nations", "secretary-general|secretary general|general secretary|head", "united nations|un|uno", "1946", true),
    o("president of the European Commission", "president|head", "european commission|eu commission|commission", "1958", true),
    o("president of South Africa", PRES, "south africa|south african", "1994", false),
    o("president of China", PRES, "china|chinese|people's republic of china", "1983", false),
    o("prime minister of Spain", PM, "spain|spanish", "1976", false),
    o("king of Spain", "king|monarch|queen", "spain|spanish", "1975", false),
    o("president of Brazil", PRES, "brazil|brazilian", "1985", false),
    o("president of Mexico", PRES, "mexico|mexican", "1934", false),
    o("president of Argentina", PRES, "argentina|argentine|argentinian", "1983", false),
    o("prime minister of Israel", PM, "israel|israeli", "1948", true),
    o("president of Ukraine", PRES, "ukraine|ukrainian", "1991", true),
    o("president of Poland", PRES, "poland|polish", "1989", false),
    o("president of Turkey", PRES, "turkey|turkish|turkiye", "1923", true),
    o("chancellor of Austria", "chancellor|federal chancellor", "austria|austrian", "1970", false),
    o("president of Austria", "president|federal president", "austria|austrian", "1945", false),
    o("prime minister of the Netherlands", PM, "netherlands|holland|dutch", "1945", false),
    o("monarch of the Netherlands", KING, "netherlands|holland|dutch", "1815", true),
    o("king of the Belgians", "king|monarch", "belgians|belgium|belgian", "1831", true),
    o("prime minister of Belgium", PM, "belgium|belgian", "1946", false),
    o("monarch of Sweden", KING, "sweden|swedish", "1818", false),
    o("prime minister of Sweden", PM, "sweden|swedish", "1946", false),
    o("king of Norway", "king|monarch", "norway|norwegian", "1905", false),
    o("prime minister of Norway", PM, "norway|norwegian", "1945", false),
    o("monarch of Denmark", KING, "denmark|danish", "1808", false),
    o("prime minister of Denmark", PM, "denmark|danish", "1945", false),
    o("prime minister of Portugal", PM, "portugal|portuguese", "1976", false),
    o("president of Portugal", PRES, "portugal|portuguese", "1976", false),
    o("president of Finland", PRES, "finland|finnish", "1919", true),
    o("president of South Korea", PRES, "south korea|south korean|korea", "1948", true),
    o("president of Indonesia", PRES, "indonesia|indonesian", "1945", true),
    o("president of the Philippines", PRES, "philippines|philippine|filipino", "1946", false),
    o("president of Egypt", PRES, "egypt|egyptian", "1953", true),
];
fn office(key: &str) -> Option<&'static Office> {
    OFFICES.iter().find(|o| o.key == key)
}
/// Whether a text is one of the role words, in the singular or the plural.
fn is_role(roles: &str, t: &str) -> bool {
    roles.split('|').any(|r| t == r || t.strip_suffix('s') == Some(r) || t == "kings and queens" && r == "king" || t == "queens and kings" && r == "king" || t == "secretaries-general" && r == "secretary-general")
}
/// `us president`, `presidents of the united states`, `british prime minister`, `popes`.
pub fn read(t: &str) -> Option<Expr> {
    let t = fold(t).replace('\u{2019}', "'");
    let t = t.trim().trim_end_matches('?').trim();
    let t = t.strip_prefix("the ").unwrap_or(t);
    let hit = OFFICES.iter().find(|o| {
        if o.key.eq_ignore_ascii_case(t) { return true }
        if o.lands.is_empty() { return is_role(o.roles, t) }
        let land = |l: &str| o.lands.split('|').any(|x| x == l.strip_prefix("the ").unwrap_or(l));
        t.split_once(" of ").is_some_and(|(r, l)| is_role(o.roles, r) && land(l))
            || o.lands.split('|').any(|l| t.strip_prefix(l).and_then(|r| r.trim_start_matches("'s").strip_prefix(' ')).is_some_and(|r| is_role(o.roles, r)))
    });
    hit.map(|o| Expr::str(o.key))
}
pub fn is(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| office(t).is_some())
}
/// The name of a country behind an office: "president of the United States".
fn land(o: &Office) -> &'static str {
    let l = o.key.rsplit_once(" of ").map_or("Roman Empire", |x| x.1);
    match l.strip_prefix("the ").unwrap_or(l) { "Belgians" => "Belgium", "England and the United Kingdom" => "United Kingdom", l => l }
}
pub fn read_land(t: &str) -> Option<Expr> {
    let t = fold(t);
    let t = t.trim().trim_end_matches("'s");
    let t = t.strip_prefix("the ").unwrap_or(t);
    OFFICES.iter().find(|o| !o.lands.is_empty() && (o.lands.split('|').any(|l| l == t) || land(o).eq_ignore_ascii_case(t))).map(|o| Expr::str(land(o)))
}
pub fn is_land(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| OFFICES.iter().any(|o| !o.lands.is_empty() && land(o) == t))
}
fn of_land(l: &str, roles: &[&str]) -> Option<&'static Office> {
    OFFICES.iter().find(|o| !o.lands.is_empty() && land(o) == l && roles.iter().any(|r| o.roles.split('|').any(|x| x == *r)))
}
/// The list of a country, or whoever held the office at a moment; `{0}` is none.
fn in_land(cx: &mut Cx, a: &[Expr], roles: &[&str], what: &str) -> R {
    let l = a[0].as_str().unwrap_or("");
    let Some(o) = of_land(l, roles) else {
        return cx.refuse(No::Undefined, Say::raw(format!("There is no list of {what} for {l} here")));
    };
    let key = Expr::str(o.key);
    if a[1].args().first().and_then(Expr::as_i64) == Some(0) { holders(cx, &[key]) } else { holder(cx, &[key, a[1].clone()]) }
}
pub fn presidents(cx: &mut Cx, a: &[Expr]) -> R {
    in_land(cx, a, &["president"], "presidents")
}
pub fn prime_ministers(cx: &mut Cx, a: &[Expr]) -> R {
    in_land(cx, a, &["prime minister"], "prime ministers")
}
pub fn monarchs(cx: &mut Cx, a: &[Expr]) -> R {
    in_land(cx, a, &["king", "emperor"], "monarchs")
}
pub fn chancellors(cx: &mut Cx, a: &[Expr]) -> R {
    in_land(cx, a, &["chancellor"], "chancellors")
}
fn which(cx: &mut Cx, e: &Expr) -> R<(&'static Office, Vec<&'static Term>)> {
    let Some(o) = e.as_str().and_then(office) else { return cx.refuse(No::Input, "This office is not in the list") };
    wikidata(cx);
    Ok((o, terms().iter().filter(|t| t.office == o.key).collect()))
}
fn since(cx: &mut Cx, o: &Office) {
    cx.note(Say::raw(format!("The list of this office begins in {}. People who only stood in for a while are left out", o.since)));
    if o.key.starts_with("monarch of England") { cx.note("Dates before 1752 are by the calendar that England used then. From 1649 to 1660 there was no king") }
}
fn entry(t: &Term) -> Expr {
    rule(t.who, Expr::str(t.time()))
}
/// The day until which the lists were followed.
fn today() -> When {
    When { y: MADE[0], m: MADE[1], d: MADE[2] }
}
fn stand(cx: &mut Cx) {
    cx.note(Say::raw(format!("As of {}, when the list was made. Whoever took office later is not in it", show(today()))));
}
pub fn holders(cx: &mut Cx, a: &[Expr]) -> R {
    let (o, v) = which(cx, &a[0])?;
    since(cx, o);
    if o.key != "Roman emperor" && o.key != "leader of the Soviet Union" { stand(cx) }
    Ok(Out::Done(Expr::list(v.into_iter().map(entry).collect())))
}
pub fn holder(cx: &mut Cx, a: &[Expr]) -> R {
    let ((o, v), m) = (which(cx, &a[0])?, get(&a[1]));
    let later = if m > today() { coming(o) } else { None };
    if m > today() && later.is_none() { return cx.refuse(No::Undefined, Say::raw(format!("The list ends on {}, when it was made", show(today())))) }
    // A term touches a year, a month or a day unless it ends before or begins after
    let head = |w: When| [w.y, w.m, w.d];
    let known = |a: [i64; 3], b: [i64; 3]| { let n = a.iter().zip(&b).take_while(|(x, y)| **x != 0 && **y != 0).count(); a[..n].cmp(&b[..n]) };
    let hit: Vec<_> = v.iter().copied().chain(later.map(|c| &c.0)).filter(|t| when(t.from).is_some_and(|s| known(head(s.0), head(m)).is_le()) && when(t.to).is_none_or(|e| known(head(e.0), head(m)).is_ge())).collect();
    if let Some((t, note)) = later {
        if hit.is_empty() { return cx.refuse(No::Undefined, Say::raw(format!("{note}. Who follows was not known when the list was made, on {}", show(today())))) }
        cx.note(Say::raw(format!("{note}. Who follows on {} was not known when the list was made", t.who)));
    }
    if hit.is_empty() {
        let first = v.first().and_then(|t| when(t.from)).is_some_and(|s| m < s.0);
        return cx.refuse(No::Undefined, Say::raw(if first { format!("The list of this office begins in {}", o.since) } else { format!("The list has nobody in this office in {}: it was vacant, or somebody only stood in", show(m)) }));
    }
    if hit.len() > 1 && m.d == 0 { cx.note(Say::raw(format!("The office changed hands in {}", show(m)))) }
    if hit.iter().any(|t| t.to.is_empty()) { stand(cx) }
    if o.key.starts_with("monarch of England") && m.y < 1752 { since(cx, o) }
    Ok(Out::Done(Expr::list(hit.into_iter().map(entry).collect())))
}
/// Everybody who held an office at some time between two moments.
pub fn during(cx: &mut Cx, a: &[Expr]) -> R {
    let ((o, v), [s, e]) = (which(cx, &a[0])?, span(&a[1]));
    // The end of a year or a month is its last day
    let e = When { m: if e.m == 0 { 12 } else { e.m }, d: if e.d == 0 { 31 } else { e.d }, ..e };
    let first = v.first().and_then(|t| when(t.from)).map_or(s, |x| x.0);
    if e < first { return cx.refuse(No::Undefined, Say::raw(format!("The list of this office begins in {}", o.since))) }
    if s < first { since(cx, o) }
    if e > today() { stand(cx) }
    let hit: Vec<_> = v.into_iter().filter(|t| when(t.from).is_some_and(|x| x.0 <= e) && when(t.to).is_none_or(|x| x.0 >= s)).map(entry).collect();
    if hit.is_empty() { return cx.refuse(No::Undefined, Say::raw(format!("The list has nobody in this office from {}: it was vacant, or somebody only stood in", said_span(&a[1])))) }
    Ok(Out::Done(Expr::list(hit)))
}
/// The four presidents of the United States who were killed in office, with the day of their death.
pub fn killed(cx: &mut Cx, _: &[Expr]) -> R {
    wikidata(cx);
    cx.note("The day of the death. James A. Garfield was shot on 2 July 1881 and William McKinley on 6 September 1901; the others died within a day");
    Ok(Out::Done(Expr::list(["Abraham Lincoln", "James A. Garfield", "William McKinley", "John F. Kennedy"].iter().filter_map(|w| Some(rule(*w, Expr::str(at(w)?.died)))).collect())))
}
pub fn now(cx: &mut Cx, a: &[Expr]) -> R {
    let t = current(cx, a)?;
    Ok(Out::Done(Expr::list(vec![entry(t)])))
}
/// Whoever holds an office on the day of the question, as far as a list can know.
fn current(cx: &mut Cx, a: &[Expr]) -> R<&'static Term> {
    let ((o, v), day) = (which(cx, &a[0])?, on(cx, &a[1])?);
    let t = v.last().filter(|t| when(t.to).is_none_or(|e| e.0 >= today()));
    let Some(t) = t else { return cx.refuse(No::Undefined, Say::raw(format!("Nobody holds this office today. The last was {}", v.last().map_or("nobody", |t| t.who)))) };
    // After a year too much has changed for a list to speak about today
    if (day.y - MADE[0]) * 12 + day.m - MADE[1] > 12 {
        return cx.refuse(No::Undefined, Say::raw(format!("My list was made on {} and is too old for today. Then it was {}, {}", show(today()), t.who, t.time())));
    }
    cite(cx, "Wikidata, compared with CIA World Leaders or a page of the office itself, December 2026");
    if let Some((next, note)) = coming(o) {
        cx.note(Say::raw((*note).into()));
        if when(next.to).is_some_and(|e| day > e.0) { return cx.refuse(No::Undefined, Say::raw(format!("{note}. Who followed was not known when this list was made, on {}", show(today())))) }
        if when(next.from).is_some_and(|s| day >= s.0) { return Ok(next) }
    }
    let end = ENDS.iter().find(|e| e.0 == o.key).map_or(t.to, |e| e.1);
    if when(end).is_some_and(|e| day > e.0) {
        return cx.refuse(No::Undefined, Say::raw(format!("My list was made on {}, and the term of {} ended on {end}. Who followed is not in it", show(today()), t.who)));
    }
    stand(cx);
    Ok(t)
}
/// The refusals and the notes are those of [`now`].
pub fn age_now(cx: &mut Cx, a: &[Expr]) -> R {
    let who = current(cx, a)?.who;
    if at(who).is_none() { return cx.refuse(No::Undefined, Say::raw(format!("That is {who}, whose birthday is not in this table"))) }
    cx.note(Say::raw(format!("That is {who}")));
    crate::life::age_on(cx, &[Expr::call("Entity", vec![Expr::str("Person"), Expr::str(who)]), a[1].clone()])
}
/// Counted as the country counts: in the United States somebody who comes back later is counted again.
fn numbered(o: &Office, v: &[&'static Term]) -> Vec<&'static Term> {
    let mut seen = vec![];
    v.iter().filter(|t| o.key.ends_with("president of the United States") && o.key.starts_with('p') || { let new = !seen.contains(&t.who); seen.push(t.who); new }).copied().collect()
}
pub fn nth(cx: &mut Cx, a: &[Expr]) -> R {
    let ((o, v), n) = (which(cx, &a[1])?, a[0].as_i64().unwrap_or(0));
    if !o.whole { return cx.refuse(No::Unsupported, Say::raw(format!("The list of this office begins in {}, and there were others before, so they cannot be counted", o.since))) }
    let v = numbered(o, &v);
    match usize::try_from(n - 1).ok().and_then(|k| v.get(k)) {
        Some(t) => {
            cx.note(if v.len() == terms().iter().filter(|t| t.office == o.key).count() { "Counted by terms: whoever came back after somebody else is counted twice" } else { "Counted by persons: whoever came back later keeps the first number" });
            Ok(Out::Done(Expr::list(vec![entry(t)])))
        }
        None => cx.refuse(No::Undefined, Say::raw(format!("There were only {} up to December 2026", v.len()))),
    }
}
pub fn nth_president(cx: &mut Cx, a: &[Expr]) -> R {
    match of_land(a[1].as_str().unwrap_or(""), &["president"]) {
        Some(o) => nth(cx, &[a[0].clone(), Expr::str(o.key)]),
        None => cx.refuse(No::Undefined, "There is no list of presidents for this country here"),
    }
}
pub fn last(cx: &mut Cx, a: &[Expr]) -> R {
    let (o, v) = which(cx, &a[0])?;
    since(cx, o);
    match v.last() { Some(t) => Ok(Out::Done(Expr::list(vec![entry(t)]))), None => cx.refuse(No::Undefined, "Nobody is in the list") }
}
pub fn many(cx: &mut Cx, a: &[Expr]) -> R {
    let (o, v) = which(cx, &a[0])?;
    let mut who: Vec<_> = v.iter().map(|t| t.who).collect();
    who.sort_unstable();
    who.dedup();
    since(cx, o);
    stand(cx);
    let mut out = vec![rule(format!("people since {}", o.since), (who.len() as i64).into())];
    if who.len() < v.len() { out.push(rule("times that the office was taken, with those who came back", (v.len() as i64).into())) }
    Ok(Out::Done(Expr::list(out)))
}
pub fn presidents_count(cx: &mut Cx, a: &[Expr]) -> R {
    match of_land(a[0].as_str().unwrap_or(""), &["president"]) {
        Some(o) => many(cx, &[Expr::str(o.key)]),
        None => cx.refuse(No::Undefined, "There is no list of presidents for this country here"),
    }
}
pub fn held_by(cx: &mut Cx, a: &[Expr]) -> R {
    let p = person(cx, &a[0])?;
    let v: Vec<_> = of(p.key).collect();
    if v.is_empty() { return cx.refuse(No::Undefined, Say::raw(format!("{} held none of the {} offices whose lists are here: presidents, prime ministers and monarchs of 32 countries, popes and a few more", p.key, OFFICES.len()))) }
    wikidata(cx);
    if v.iter().any(|t| t.to.is_empty()) { stand(cx) }
    Ok(Out::Done(Expr::list(v.into_iter().map(|t| rule(t.office, Expr::str(t.time()))).collect())))
}
/// 4,422 days are 12 years and 1 month: 487 days are 16 months.
fn duration(days: i64) -> String {
    let m = (days * 16 + 243) / 487;
    let s = |n: i64, w: &str| format!("{n} {w}{}", if n == 1 { "" } else { "s" });
    match (m / 12, m % 12) {
        _ if days < 60 => s(days, "day"),
        (0, m) => s(m, "month"),
        (y, 0) => s(y, "year"),
        (y, m) => format!("{} and {}", s(y, "year"), s(m, "month")),
    }
}
pub fn how_long(cx: &mut Cx, a: &[Expr]) -> R {
    let p = person(cx, &a[0])?;
    let v: Vec<_> = of(p.key).collect();
    if v.is_empty() { return held_by(cx, a) }
    wikidata(cx);
    if v.iter().any(|t| t.to.is_empty()) { stand(cx) }
    cx.note("To the nearest month");
    Ok(Out::Done(Expr::list(v.into_iter().map(|t| rule(format!("{}, {}", t.office, t.time()), Expr::str(duration(t.long(today()))))).collect())))
}
fn beside(cx: &mut Cx, a: &[Expr], after: bool) -> R {
    let p = person(cx, &a[0])?;
    let mut out = vec![];
    for t in of(p.key) {
        let v: Vec<_> = terms().iter().filter(|x| x.office == t.office).collect();
        let k = v.iter().position(|x| std::ptr::eq(*x, t)).unwrap_or(0);
        let next = if k + 1 == v.len() { office(t.office).and_then(coming) } else { None };
        if let (true, Some((c, note))) = (after, next) {
            cx.note(Say::raw((*note).into()));
            out.push(rule(format!("{}, {}", t.office, t.time()), Expr::str(format!("{}, {}, as caretaker", c.who, c.time()))));
            continue;
        }
        let x = if after { v.get(k + 1) } else { k.checked_sub(1).map(|k| &v[k]) };
        out.push(match x {
            Some(x) => rule(format!("{}, {}", t.office, t.time()), Expr::str(format!("{}, {}", x.who, x.time()))),
            None => rule(format!("{}, {}", t.office, t.time()), Expr::str(if after { "nobody yet, or the list ends there" } else { "nobody in the list, which begins there" })),
        });
    }
    if out.is_empty() { return held_by(cx, a) }
    wikidata(cx);
    cx.note("People who only stood in for a while are left out");
    Ok(Out::Done(Expr::list(out)))
}
pub fn after(cx: &mut Cx, a: &[Expr]) -> R {
    beside(cx, a, true)
}
pub fn before(cx: &mut Cx, a: &[Expr]) -> R {
    beside(cx, a, false)
}
fn by_time(cx: &mut Cx, a: &[Expr], long: bool) -> R {
    let (o, v) = which(cx, &a[0])?;
    let mut sum: Vec<(&str, i64, bool)> = vec![];
    for t in v {
        let d = t.long(today());
        match sum.iter_mut().find(|x| x.0 == t.who) { Some(x) => { x.1 += d; x.2 |= t.to.is_empty() } None => sum.push((t.who, d, t.to.is_empty())) }
    }
    // Whoever is still in office cannot have had the shortest time
    if !long { sum.retain(|x| !x.2) }
    sum.sort_by(|a, b| if long { b.1.cmp(&a.1) } else { a.1.cmp(&b.1) });
    since(cx, o);
    stand(cx);
    cx.note("All times in the office together, to the nearest month");
    Ok(Out::Done(Expr::list(sum.into_iter().take(5).map(|(w, d, now)| rule(w, Expr::str(format!("{}{}", duration(d), if now { ", still in office" } else { "" })))).collect())))
}
pub fn longest(cx: &mut Cx, a: &[Expr]) -> R {
    by_time(cx, a, true)
}
pub fn shortest(cx: &mut Cx, a: &[Expr]) -> R {
    by_time(cx, a, false)
}
fn by_age(cx: &mut Cx, a: &[Expr], young: bool) -> R {
    let (o, v) = which(cx, &a[0])?;
    let mut out: Vec<(f64, i64, &Term)> = v.into_iter().filter_map(|t| {
        let (b, s, about) = alike(at(t.who)?.born, t.from)?;
        let (lo, hi) = years(b, s);
        (!about && lo == hi).then(|| (hi as f64 + ((s.m - b.m) as f64 + (s.d - b.d) as f64 / 31.0).rem_euclid(12.0) / 12.0, hi, t))
    }).collect();
    out.sort_by(|a, b| if young { a.0.total_cmp(&b.0) } else { b.0.total_cmp(&a.0) });
    if out.is_empty() { return cx.refuse(No::Undefined, "The birthdays or the days in office are not known well enough") }
    since(cx, o);
    cx.note("Age on the first day in office");
    Ok(Out::Done(Expr::list(out.into_iter().take(5).map(|(_, n, t)| rule(format!("{}, {}", t.who, only_year(t.from)), n.into())).collect())))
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
    fn every_office_has_terms_in_order() {
        for o in OFFICES {
            let v: Vec<_> = terms().iter().filter(|t| t.office == o.key).collect();
            assert!(v.len() > 1, "{}", o.key);
            assert!(v.windows(2).all(|w| when(w[0].from).unwrap().0 <= when(w[1].from).unwrap().0), "{}", o.key);
            assert!(v[..v.len() - 1].iter().all(|t| !t.to.is_empty()), "{}", o.key);
            assert_eq!(read(o.key).unwrap().as_str(), Some(o.key));
        }
        assert!(terms().iter().all(|t| office(t.office).is_some() && at(t.who).is_some()));
        assert!(ENDS.iter().all(|(o, d)| office(o).is_some() && when(d).is_some_and(|w| w.0 > today())));
        assert!(COMING.iter().all(|(t, _)| office(t.office).is_some() && when(t.from).unwrap().0 > today()));
    }
    /// Nobody leaves an office long after the next one took it.
    #[test]
    fn terms_do_not_overlap() {
        for o in OFFICES {
            let v: Vec<_> = terms().iter().filter(|t| t.office == o.key).collect();
            // William III and Mary II reigned together
            for w in v.windows(2).filter(|w| w[0].who != "Mary II") {
                let (e, s) = (when(w[0].to).unwrap().0, when(w[1].from).unwrap().0);
                assert!(e <= s || e.d == 0 || s.d == 0 || count(e) - count(s) <= 1, "{}: {} {} {}", o.key, w[0].who, w[0].time(), w[1].from);
            }
        }
    }
    #[test]
    fn as_people_call_them() {
        for (t, k) in [("us presidents", "president of the United States"), ("the prime minister of the uk", "prime minister of the United Kingdom"), ("British kings and queens", "monarch of England and the United Kingdom"), ("popes", "pope"), ("head of the un", "secretary-general of the United Nations"), ("american vice president", "vice president of the United States")] {
            assert_eq!(read(t).unwrap().as_str(), Some(k), "{t}");
        }
        assert!(read("president").is_none() && read("president of the chess club").is_none() && read("us").is_none());
    }
}
