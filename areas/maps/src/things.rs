//! Mountains, rivers, lakes, islands, deserts, oceans: names, which are always there, and figures, which are a pack.
use crate::geodesic::P;
use crate::place::*;
use quod_area::unit::quantity;
use quod_area::{pack, say, Cx, No, Pack, R};
use quod_expr::Expr;
use std::collections::HashMap;
use std::sync::OnceLock;

pub struct Name {
    pub sort: Sort,
    pub name: &'static str,
    also: Vec<&'static str>,
    /// The name alone means the country.
    land: bool,
    /// What lies deepest in an ocean, and its mean depth.
    deep: Option<(&'static str, &'static str)>,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sort { Mountain, River, Lake, Island, Desert, Ocean }
use Sort::*;
/// Each with its letter in the table, the word for one and for many, the word that names carry, and the figure that ranks it.
const SORTS: [(Sort, char, &str, &str, &str, Figure); 6] = [
    (Mountain, 'm', "mountain", "mountains", "mount", Figure::Height), (River, 'r', "river", "rivers", "river", Figure::Length), (Lake, 'l', "lake", "lakes", "lake", Figure::Area),
    (Island, 'i', "island", "islands", "island", Figure::Area), (Desert, 'd', "desert", "deserts", "desert", Figure::Area), (Ocean, 'o', "ocean", "oceans", "ocean", Figure::Area),
];
impl Sort {
    fn row(self) -> &'static (Sort, char, &'static str, &'static str, &'static str, Figure) {
        SORTS.iter().find(|s| s.0 == self).unwrap_or(&SORTS[0])
    }
    pub fn one(self) -> &'static str { self.row().2 }
    pub fn many(self) -> &'static str { self.row().3 }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Figure { Height, Length, Area, Depth }
impl Figure {
    pub fn word(self) -> &'static str {
        ["height", "length", "area", "depth"][self as usize]
    }
    pub fn unit(self) -> &'static str {
        ["m", "km", "km^2", "m"][self as usize]
    }
}
/// The whole table begins with the names, so that a question is understood without the figures.
pub fn names() -> &'static [Name] {
    static ALL: OnceLock<Vec<Name>> = OnceLock::new();
    ALL.get_or_init(|| include_str!("names.txt").lines().filter_map(|l| {
        let (l, deep) = match l.split_once('#') { Some((l, d)) => (l, d.split_once('#')), None => (l, None) };
        let c = l.chars().next()?;
        let mut w = l[1..].split('|');
        Some(Name { sort: SORTS.iter().find(|s| s.1 == c.to_ascii_lowercase())?.0, name: w.next()?, also: w.collect(), land: c.is_ascii_uppercase(), deep })
    }).collect())
}
/// "mt everest" is "mount everest".
fn folded(t: &str) -> String {
    let t = plain(t);
    t.strip_prefix("mt ").map(|r| format!("mount {r}")).unwrap_or(t)
}
fn index() -> &'static HashMap<String, Vec<usize>> {
    static BY: OnceLock<HashMap<String, Vec<usize>>> = OnceLock::new();
    BY.get_or_init(|| {
        let mut m: HashMap<String, Vec<usize>> = HashMap::new();
        for (k, n) in names().iter().enumerate() {
            for w in std::iter::once(&n.name).chain(&n.also) { let v = m.entry(folded(w)).or_default(); if !v.contains(&k) { v.push(k) } }
        }
        m
    })
}
/// A thing of a sort, where the question says which sort is meant: "how long is the mississippi", "depth of baikal".
pub fn find_as(sorts: &[Sort], t: &str) -> Option<usize> {
    let t = folded(t);
    let at = |t: &str| index().get(t).and_then(|v| v.iter().copied().find(|k| sorts.contains(&names()[*k].sort)));
    if let Some(k) = at(&t) { return Some(k) }
    sorts.iter().find_map(|s| {
        let w = s.row().4;
        let bare = t.strip_prefix(&format!("{w} ")).or(t.strip_suffix(&format!(" {w}"))).map(|r| r.strip_prefix("of ").unwrap_or(r)).unwrap_or(&t);
        [bare.to_string(), format!("{w} {bare}"), format!("{bare} {w}")].iter().find_map(|t| at(t).filter(|k| names()[*k].sort == *s))
    })
}
/// The name by which a thing is found again: a river that is called like a country keeps its word, the Niger River.
pub fn own_name(k: usize) -> String {
    let n = &names()[k];
    own(n.sort, n.land, n.name)
}
fn own(sort: Sort, land: bool, name: &str) -> String {
    if land && sort == River { format!("{name} River") } else { name.into() }
}
/// For the index: a text without one of these is none of this kind.
pub fn every(f: &mut dyn FnMut(&str)) {
    names().iter().for_each(|n| { f(n.name); n.also.iter().for_each(|a| f(a)) })
}
/// A thing by its own name, where nothing else in the question says what is meant.
pub fn find(t: &str) -> Option<usize> {
    let t = folded(t);
    let own = index().get(&t).and_then(|v| v.iter().copied().find(|k| !names()[*k].land));
    // With the word for its sort there is no doubt: "river nile", "island of malta"
    own.or_else(|| SORTS.iter().filter(|s| t.split(' ').any(|w| w == s.4)).find_map(|s| find_as(&[s.0], &t)))
}

// ---------- the figures ----------

static THINGS: Pack = pack!("things.txt");
pub struct Thing {
    pub sort: Sort,
    land: bool,
    pub name: &'static str,
    pub parts: &'static str,
    /// Countries where it lies, by two letters.
    pub lands: Vec<&'static str>,
    pub at: Option<P>,
    /// A figure of the main source, and that of the other where it says something else.
    figures: [Vec<(&'static str, bool)>; 4],
    deep: Option<(&'static str, &'static str)>,
}
fn things() -> &'static [Thing] {
    static ALL: OnceLock<Vec<Thing>> = OnceLock::new();
    ALL.get_or_init(|| THINGS.text().lines().filter(|l| !l.starts_with('#')).zip(names()).map(|(l, n)| {
        let c: Vec<&'static str> = l.split('\t').collect();
        let cell = |k: usize| c.get(k).copied().unwrap_or("");
        let figure = |k| cell(k).split(' ').filter(|x| x.len() > 1).map(|x| (&x[..x.len() - 1], x.ends_with('f'))).collect();
        let at = cell(2).split_once(' ').and_then(|(a, b)| Some([a.parse().ok()?, b.parse().ok()?]));
        Thing { sort: n.sort, land: n.land, name: n.name, parts: cell(0), lands: cell(1).split(' ').filter(|x| !x.is_empty()).collect(), at, figures: [figure(3), figure(4), figure(5), figure(6)], deep: n.deep }
    }).collect())
}
pub fn thing(k: usize) -> &'static Thing {
    &things()[k.min(things().len() - 1)]
}
impl Thing {
    /// Its name and the other ones it goes by.
    pub fn called(&self) -> impl Iterator<Item = &'static str> + '_ {
        names().iter().filter(|n| n.sort == self.sort && n.name == self.name).flat_map(|n| std::iter::once(n.name).chain(n.also.iter().copied()))
    }
    /// With the article that belongs to it, for a sentence.
    pub fn the(&self) -> String {
        let bare = matches!(self.name, "Matterhorn" | "Zugspitze" | "Eiger" | "Jungfrau" | "Dom" | "Brocken" | "Großglockner" | "Dead Sea" | "Caspian Sea" | "Aral Sea" | "Sea of Galilee" | "Great Salt Lake" | "Feldberg" | "Watzmann" | "Ortler" | "Marmolada" | "Weisshorn" | "Barre des Écrins" | "Wildspitze" | "Säntis" | "Isle of Skye" | "Isle of Wight" | "Isle of Man" | "Chiemsee");
        if bare || matches!(self.sort, River | Desert | Ocean) { format!("the {}", self.name) } else { self.name.into() }
    }
    pub fn figure(&self, f: Figure) -> Option<Expr> {
        self.figures[f as usize].first().and_then(|x| quod_area::unit::exact(x.0)).map(|v| quantity(v, f.unit()))
    }
    pub fn size(&self, f: Figure) -> Option<f64> {
        self.figures[f as usize].first().and_then(|x| x.0.parse().ok())
    }
}
/// Names the sources of the figures, and the second figure where they differ.
fn from(cx: &mut Cx, t: &Thing, f: Figure) {
    let v = &t.figures[f as usize];
    let who = |f: bool| if f { "the CIA World Factbook" } else { "Wikidata" };
    for x in v { source_of(cx, x.1) }
    if let [a, b] = v[..] {
        cx.note(say!("This is the figure of {a}; {b} has {x}. Sources differ because it is hard to say where such a thing begins and ends", a = who(a.1), b = who(b.1), x = quantity(quod_area::unit::exact(b.0).unwrap_or(Expr::null()), f.unit())));
    }
}
fn source_of(cx: &mut Cx, factbook: bool) {
    if factbook { source(cx, "CIA World Factbook", "natural features, last edition, February 2026", "public domain") } else { source(cx, "Wikidata", "natural features", "CC0 1.0") }
}
pub fn cited(cx: &mut Cx, t: &Thing) {
    source_of(cx, t.sort == Ocean)
}
const SMALL_ONES: &str = "Some sources count the small islands close to an island with it, so another list can differ by a few percent";
/// One figure of one thing, such as the height of a mountain.
pub fn figure(cx: &mut Cx, e: &Expr, sorts: &[Sort], f: Figure) -> R {
    let Some(k) = e.as_str().and_then(|n| find_as(sorts, n)) else { return cx.refuse(No::Input, say!("The table here has no {sort} of the name {e}", sort = sorts[0].one(), e)) };
    let t = thing(k);
    let Some(v) = t.figure(f) else { return cx.refuse(No::Unsupported, say!("There is no figure for the {f} of {name} here", f = f.word(), name = t.the())) };
    from(cx, t, f);
    if let (Figure::Depth, Some((at, mean))) = (f, t.deep) {
        cx.note(say!("At the deepest place, {at}. On average it is {mean} m deep", at, mean));
    }
    match t.name {
        "Mississippi" | "Missouri" => cx.note("Together the Missouri and the Mississippi below it make a river of 6275 km, by the CIA World Factbook"),
        "Mount Everest" => cx.note("Above the sea level. The top of Chimborazo is farther from the centre of the Earth, and Mauna Kea is higher from its foot on the sea floor"),
        "Mount Tambora" | "Krakatoa" | "Mount St. Helens" => cx.note("This is its height today, after its great eruption"),
        _ if t.sort == Island => cx.note(SMALL_ONES),
        _ => {}
    }
    done(v)
}

// ---------- the largest and the longest ----------

const PARTS: [(&str, &str); 9] = [("the world", ""), ("Africa", "Africa"), ("Antarctica", "Antarctica"), ("Asia", "Asia"), ("Europe", "Europe"), ("North America", "North America"), ("South America", "South America"), ("Oceania", "Oceania"), ("Australia", "Oceania")];
pub fn part(t: &str) -> Option<&'static str> {
    let t = plain(t);
    PARTS.iter().find(|p| plain(p.0) == t || p.1.is_empty() && matches!(t.as_str(), "earth" | "all" | "world" | "planet")).map(|p| if p.0 == "Australia" { "Oceania" } else { p.0 })
}
pub fn is_part(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| part(t).is_some())
}
pub fn read_part(t: &str) -> Option<Expr> {
    part(t).map(Expr::str)
}
/// "longest rivers in asia", "second highest mountain of europe", "5 deepest lakes": which list, where, how many and from
/// which place on. Written out in phrases this would be some hundred wordings.
pub fn read_top(t: &str) -> Option<Expr> {
    let t = folded(t.trim().trim_end_matches(['?', '.', '!']));
    let mut w: Vec<&str> = t.split(' ').collect();
    // What such a question begins with and what stands in it without a meaning of its own
    while w.first().is_some_and(|x| matches!(*x, "what" | "which" | "whats" | "is" | "are" | "s" | "the" | "name" | "list" | "of" | "show" | "me" | "tell" | "were" | "top" | "all" | "a")) { w.remove(0); }
    if w.len() < 2 || w.len() > 14 { return None }
    let (mut count, mut from, mut fig, mut down, mut sort, mut place, mut one): (Option<i64>, i64, Option<Figure>, bool, Option<Sort>, &str, bool) = (None, 1, None, false, None, "the world", false);
    let mut k = 0;
    while k < w.len() {
        let x = w[k];
        k += 1;
        const NTH: [&str; 10] = ["first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth"];
        const NUMBERS: [&str; 11] = ["", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten"];
        if let Some(n) = NTH.iter().position(|n| *n == x).map(|n| n as i64 + 1).or_else(|| ["st", "nd", "rd", "th"].iter().find_map(|e| x.strip_suffix(e)).and_then(|n| n.parse().ok())) { from = n; one = true; continue }
        if let Some(n) = x.parse::<i64>().ok().or_else(|| NUMBERS.iter().position(|n| *n == x && !n.is_empty()).map(|n| n as i64)) { if count.replace(n).is_some() { return None } continue }
        let f = match x { "highest" | "tallest" => Some(Figure::Height), "longest" => Some(Figure::Length), "largest" | "biggest" | "greatest" => Some(Figure::Area), "deepest" => Some(Figure::Depth), "smallest" => { down = true; Some(Figure::Area) } "shallowest" => { down = true; Some(Figure::Depth) } _ => None };
        if let Some(f) = f { if fig.replace(f).is_some() { return None } continue }
        let singular = x.trim_end_matches('s');
        let s = match singular { "peak" | "summit" | "mountain" => Some(Mountain), "river" => Some(River), "lake" => Some(Lake), "island" => Some(Island), "desert" => Some(Desert), "ocean" => Some(Ocean), _ => None };
        if let Some(s) = s { if sort.replace(s).is_some() { return None } one |= singular == x; continue }
        match x {
            "in" | "of" | "on" | "s" => {
                // The rest names where: "in the whole world", "in south america"
                let mut end = w.len();
                while end > k && matches!(w[end - 1], "by" | "area" | "size" | "length" | "height" | "are" | "is" | "what" | "there") { end -= 1 }
                let rest = w[k..end].join(" ");
                place = part(rest.trim_start_matches("the ").trim_start_matches("whole ").trim_start_matches("entire "))?;
                break;
            }
            "world" | "worlds" | "earth" | "by" | "area" | "size" | "are" | "is" | "ever" | "known" | "the" => {}
            _ => match part(x).or_else(|| match x { "african" => Some("Africa"), "asian" => Some("Asia"), "european" => Some("Europe"), "australian" => Some("Oceania"), _ => None }) { Some(p) if p != "the world" => place = p, _ => return None },
        }
    }
    let (sort, mut fig) = (sort?, fig?);
    // "the largest river" is the longest one here, and "the largest mountain" the highest
    if fig == Figure::Area && matches!(sort, River | Mountain) { fig = sort.row().5 }
    let fits = match sort { Mountain => Figure::Height, River => Figure::Length, _ if fig == Figure::Depth && matches!(sort, Lake | Ocean) => Figure::Depth, _ => Figure::Area };
    // Where the table ends is no smallest one, but the oceans are all there
    if fig != fits || down && sort != Ocean { return None }
    let n = count.unwrap_or(if one { 1 } else { 10 });
    Some(Expr::call("TopFeatures", vec![Expr::str(sort.one()), Expr::str(if down { "smallest" } else { fig.word() }), Expr::str(place), Expr::from(n), Expr::from(from)]))
}
pub fn is_top(e: &Expr) -> bool {
    // As it is asked, and as it is answered
    let row = |r: &Expr| r.args_of("Rule").is_some_and(|r| r[1].args_of("Quantity").is_some() && r[0].as_str().is_some_and(|n| names().iter().any(|x| own(x.sort, x.land, x.name) == n)));
    e.args_of("TopFeatures").is_some_and(|a| a.len() == 5) || e.is_list() && !e.args().is_empty() && e.args().iter().all(row)
}
pub fn said_top(e: &Expr) -> String {
    let Some(a) = e.args_of("TopFeatures") else { return rows_said(e) };
    let t = |k: usize| a.get(k).and_then(Expr::as_str).unwrap_or("");
    let n = |k: usize| a.get(k).and_then(Expr::as_i64).unwrap_or(1);
    let word = match (t(0), t(1)) { (_, "smallest") => "smallest", ("mountain", _) => "highest", ("river", _) => "longest", (_, "depth") => "deepest", _ => "largest" };
    let many = SORTS.iter().find(|s| s.2 == t(0)).map_or("", |s| if n(3) == 1 { s.2 } else { s.3 });
    let nth = if n(4) > 1 { format!("number {} of the ", n(4)) } else { "the ".into() };
    let many = if n(4) > 1 && n(3) == 1 { SORTS.iter().find(|s| s.2 == t(0)).map_or("", |s| s.3) } else { many };
    format!("{nth}{}{word} {many} of {}", if n(3) > 1 { format!("{} ", n(3)) } else { String::new() }, t(2))
}
/// "Nile = 6650 km, Amazon = 6400 km": a list that is worked out.
fn rows_said(e: &Expr) -> String {
    let row = |r: &Expr| { let q = r.args().get(1)?.args_of("Quantity")?; Some(format!("{} = {} {}", r.args()[0].as_str()?, q[0].as_rat()?.to_f64(), q.get(1)?.as_str()?.replace("^2", "²"))) };
    e.args().iter().filter_map(row).collect::<Vec<_>>().join(", ")
}
pub fn is_sort(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| SORTS.iter().any(|s| s.2 == t))
}
pub fn read_sort(t: &str) -> Option<Expr> {
    let t = plain(t);
    SORTS.iter().find(|s| s.2 == t || s.3 == t).map(|s| Expr::str(s.2))
}
pub fn is_figure(e: &Expr) -> bool {
    matches!(e.as_str(), Some("height" | "length" | "area" | "depth" | "smallest"))
}
pub fn top(cx: &mut Cx, a: &[Expr]) -> R {
    let sort = SORTS.iter().find(|s| Some(s.2) == a[0].as_str()).map_or(Mountain, |s| s.0);
    let down = a[1].as_str() == Some("smallest");
    let f = [Figure::Height, Figure::Length, Figure::Area, Figure::Depth].into_iter().find(|f| Some(f.word()) == a[1].as_str()).unwrap_or(sort.row().5);
    let place = a[2].as_str().and_then(part).unwrap_or("the world");
    let (n, from) = (a[3].as_i64().unwrap_or(10), a[4].as_i64().unwrap_or(1));
    if !(1..=50).contains(&n) || !(1..=100).contains(&from) { return cx.refuse(No::Input, "Ask for up to 50 of them") }
    if down && sort != Ocean { return cx.refuse(No::Unsupported, say!("The table here does not have the small ones, so it cannot say which {s} is the smallest", s = sort.one())) }
    let inside = |t: &&Thing| place == "the world" || t.parts.split(',').any(|p| p == place);
    let all = || things().iter().filter(|t| t.sort == sort).filter(inside);
    let mut v: Vec<&Thing> = all().filter(|t| t.size(f).is_some()).collect();
    if sort == River {
        // Counted once: the river with its longest feeder where that is usual
        let joined: Vec<&str> = v.iter().filter(|t| t.name.contains('-')).flat_map(|t| t.name.split('-')).collect();
        v.retain(|t| !joined.contains(&t.name));
        if !joined.is_empty() { cx.note("Mississippi and Missouri, Yenisey and Angara, Ob and Irtysh are counted as one river each, as in most lists") }
    }
    v.sort_by(|a, b| { let o = b.size(f).unwrap_or(0.0).total_cmp(&a.size(f).unwrap_or(0.0)); if down { o.reverse() } else { o } });
    if v.is_empty() || from as usize > v.len() { return cx.refuse(No::Unsupported, say!("There are not so many {sort} of {place} in the table here", sort = sort.many(), place)) }
    let v = &v[from as usize - 1..(from as usize - 1 + n as usize).min(v.len())];
    if sort != Ocean && (n > 1 || from > 1) { cx.note("From the well-known ones that the table here has. Lists differ, because it is hard to say where such things begin and end") }
    let bare: Vec<&str> = all().filter(|t| sort == Desert && t.size(f).is_none() && !matches!(t.name, "Libyan Desert" | "Nubian Desert")).map(|t| t.name).collect();
    if !bare.is_empty() { cx.note(say!("There is no figure here for {names}, so the list goes without", names = bare.join(", "))) }
    match (sort, f) {
        (Desert, _) if place == "the world" => cx.note("Deserts of sand and rock. The cold deserts at the poles are larger than the Sahara: Antarctica with 14.2 million km^2, and the Arctic"),
        (Island, _) if place == "the world" => { cx.note("Australia counts as a continent and not as an island"); cx.note(SMALL_ONES) }
        (Island, _) => cx.note(SMALL_ONES),
        (Lake, Figure::Area) if v.iter().any(|t| t.name == "Caspian Sea") => cx.note("The Caspian Sea is counted as a lake, though its water is salty"),
        (Mountain, _) if place == "Europe" => cx.note("Mount Elbrus stands in the Caucasus and is counted with Europe here. Who draws the border farther north takes Mont Blanc"),
        (Mountain, _) if place == "Oceania" => cx.note("With New Guinea. On the mainland of Australia it is Mount Kosciuszko, 2228 m"),
        _ => {}
    }
    for x in v { from_quiet(cx, x, f) }
    done(Expr::list(v.iter().map(|t| rule(own(t.sort, t.land, t.name), t.figure(f).unwrap_or(Expr::null()))).collect()))
}
fn from_quiet(cx: &mut Cx, t: &Thing, f: Figure) {
    if let Some(x) = t.figures[f as usize].first() { source_of(cx, x.1) }
}
/// What is known about a thing whose name stands alone.
pub fn about(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(k) = a[0].as_str().and_then(find) else { return cx.refuse(No::Input, say!("There is no mountain, river, lake, island, desert or ocean of the name {e} in the table here", e = a[0])) };
    let t = thing(k);
    let mut v = vec![rule("name", Expr::str(own_name(k))), rule("what", Expr::str(t.sort.one()))];
    for f in [Figure::Height, Figure::Length, Figure::Area, Figure::Depth] {
        if let Some(x) = t.figure(f) {
            from(cx, t, f);
            v.push(rule(if t.sort == Lake && f == Figure::Height { "height of its water above the sea" } else { f.word() }, x));
        }
    }
    let mut l: Vec<&str> = vec![];
    for c in &t.lands { l.extend(crate::lands::name(c)) }
    if !l.is_empty() { v.push(rule(if l.len() == 1 { "country" } else { "countries" }, Expr::str(l.join(", ")))) } else if !t.parts.is_empty() { v.push(rule("continent", Expr::str(t.parts.replace(',', ", ")))) }
    if let Some(p) = t.at { v.push(rule("position", position(p, 2))) }
    done(Expr::list(v))
}
pub fn said_card(e: &Expr) -> String {
    e.args_of("FeatureCard").and_then(|a| a.first()?.as_str()).map_or_else(|| said_place(e), String::from)
}
