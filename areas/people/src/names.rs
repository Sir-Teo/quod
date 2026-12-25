//! First names and surnames counted: everybody in the United States in 2020, and its children by year of birth.
use crate::table::rule;
use quod_area::draw::Picture;
use quod_area::{fold, pack, Cx, No, Out, Pack, Say, R};
use quod_expr::{Expr, Source};
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

static FIRST: Pack = pack!("first.txt");
static LAST: Pack = pack!("last.txt");
static YEARS: Pack = pack!("years.txt");
const CENSUS: &str = "US Census Bureau, frequently occurring names in the 2020 census";
const BIRTHS: &str = "US Social Security Administration, names of children by year of birth 1880 to 2017 (package babynames 1.0.1)";
pub const LAST_YEAR: i64 = 2017;
const FIRST_YEAR: i64 = 1880;
/// Whoever has a name rarer than the last one of the lists is counted there under "all other names".
const LEAST: [i64; 2] = [400, 1000];

fn cite(cx: &mut Cx, name: &str, licence: &str) {
    let mut s = Source::new(name, "");
    (s.licence, s.retrieved) = (licence.into(), "2026-12-25".into());
    cx.source(Arc::new(s));
}
/// Men and women with a first name, or everybody with a surname in the first of the two: the most frequent first, behind
/// the sums over all people counted.
struct Count {
    all: [i64; 2],
    rows: Vec<(&'static str, [i64; 2])>,
    at: HashMap<&'static str, usize>,
}
fn count(last: bool) -> &'static Count {
    static ALL: [OnceLock<Count>; 2] = [OnceLock::new(), OnceLock::new()];
    ALL[last as usize].get_or_init(|| {
        let line = |l: &'static str| { let mut w = l.split(' '); let mut n = || w.next().and_then(|x| x.parse().ok()).unwrap_or(0); [n(), n()] };
        let text = if last { LAST.text() } else { FIRST.text() };
        let mut v = text.lines().filter_map(|l| l.split_once(' ')).map(|(n, c)| (n, line(c)));
        let all = v.next().map_or([1, 0], |x| x.1);
        let rows: Vec<_> = v.collect();
        Count { all, at: rows.iter().enumerate().map(|(k, r)| (r.0, k)).collect(), rows }
    })
}
/// The children of one sex with a name, year after year.
struct Born {
    name: &'static str,
    girls: bool,
    first: i64,
    n: Vec<i64>,
}
impl Born {
    fn at(&self, y: i64) -> i64 {
        usize::try_from(y - self.first).ok().and_then(|k| self.n.get(k)).copied().unwrap_or(0)
    }
    /// How many names of this sex had more children that year, and one.
    fn rank(&self, y: i64) -> usize {
        1 + born().0.iter().filter(|b| b.girls == self.girls && b.at(y) > self.at(y)).count()
    }
}
/// With the number of all children, girls and boys.
fn born() -> &'static (Vec<Born>, [Vec<i64>; 2]) {
    static ALL: OnceLock<(Vec<Born>, [Vec<i64>; 2])> = OnceLock::new();
    ALL.get_or_init(|| {
        let numbers = |t: &str| t.split(' ').map(|n| n.parse().unwrap_or(0)).collect::<Vec<i64>>();
        let (mut v, mut all) = (vec![], [vec![], vec![]]);
        for l in YEARS.text().lines() {
            match l.splitn(4, ' ').collect::<Vec<&'static str>>()[..] {
                [sex, ..] if sex.len() == 1 => all[(sex == "M") as usize] = numbers(&l[2..]),
                [name, sex, first, n] => v.push(Born { name, girls: sex == "F", first: first.parse().unwrap_or(0), n: numbers(n) }),
                _ => {}
            }
        }
        (v, all)
    })
}
fn sexes(name: &str) -> Vec<&'static Born> {
    born().0.iter().filter(|b| b.name.eq_ignore_ascii_case(name)).collect()
}
/// O'Brien and Mary-Ann are counted as OBRIEN and MARYANN.
fn plain(t: &str) -> String {
    fold(t).chars().filter(|c| c.is_alphanumeric()).collect()
}
fn capital(t: &str) -> String {
    let mut up = true;
    t.chars().map(|c| { let x = if up { c.to_uppercase().next().unwrap_or(c) } else { c }; up = c == '-' || c == ' ' || c == '\''; x }).collect()
}
/// Said as "the name bell" or "called bell", so that any one word can be a name.
pub fn read(t: &str) -> Option<Expr> {
    let t = t.trim().trim_matches('"').trim_end_matches(['?', '.']);
    let ok = (2..=20).contains(&t.chars().count()) && t.starts_with(char::is_alphabetic) && t.chars().all(|c| c.is_alphabetic() || matches!(c, '\'' | '-' | '\u{2019}'));
    let word = ["the", "a", "an", "my", "your", "name", "names", "baby", "this", "that", "it", "is", "in", "of", "what", "who"].contains(&t.to_lowercase().as_str());
    (ok && !word).then(|| Expr::str(capital(&t.to_lowercase())))
}
pub fn is(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| read(t).is_some())
}
pub fn read_full(t: &str) -> Option<Expr> {
    let (a, b) = t.trim().split_once(' ')?;
    Some(Expr::str(format!("{} {}", read(a)?.as_str()?, read(b)?.as_str()?)))
}
pub fn is_full(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| read_full(t).is_some())
}
pub fn read_sex(t: &str) -> Option<Expr> {
    Some(Expr::str(match t.trim().trim_end_matches("'s").trim_end_matches(['\'', '\u{2019}']) {
        "girl" | "girls" | "female" | "woman" | "women" | "females" => "girls",
        "boy" | "boys" | "male" | "man" | "men" | "males" => "boys",
        "baby" | "babies" | "child" | "children" | "" => "both",
        _ => return None,
    }))
}
pub fn is_sex(e: &Expr) -> bool {
    matches!(e.as_str(), Some("girls" | "boys" | "both"))
}
/// Three digits: more would say more than a census knows about a day.
fn one_in(all: i64, n: i64) -> i64 {
    let x = all as f64 / n.max(1) as f64;
    let step = 10f64.powi((x.log10().floor() as i32 - 2).max(0));
    ((x / step).round() * step) as i64
}
/// `{"people with the first name Emma" -> ...}`, by first name, by surname, or both.
fn counted(cx: &mut Cx, a: &Expr, first: bool, last: bool) -> R {
    let name = a.as_str().unwrap_or("");
    let key = plain(name);
    let mut v = vec![];
    if first {
        let c = count(false);
        if let Some(&k) = c.at.get(key.as_str()) {
            let [m, f] = c.rows[k].1;
            v.push(rule(format!("people with the first name {name}"), (m + f).into()));
            v.push(rule("women and girls", f.into()));
            v.push(rule("men and boys", m.into()));
            v.push(rule("place among the first names", (k as i64 + 1).into()));
            v.push(rule("one person in", one_in(c.all[0] + c.all[1], m + f).into()));
        }
    }
    if last {
        let c = count(true);
        if let Some(&k) = c.at.get(key.as_str()) {
            let n = c.rows[k].1[0];
            v.push(rule(format!("people with the surname {name}"), n.into()));
            v.push(rule("place among the surnames", (k as i64 + 1).into()));
            v.push(rule("one person in", one_in(c.all[0], n).into()));
        }
    }
    if v.is_empty() {
        let than = if first && last { "400 people have it as a first name and fewer than 1,000 as a surname" } else if first { "400 people have it" } else { "1,000 people have it" };
        return cx.refuse(No::Undefined, Say::raw(format!("{name} is not in the lists of names of the US census of 2020 that are kept here. So fewer than {than} there, or it is written otherwise. Figures for other countries are not here")));
    }
    cite(cx, CENSUS, "US government work, public domain");
    cx.note("In the United States at the census of 2020, with small changes that protect single persons. Quod has no such figures for other countries");
    if key != plain(&name.replace(['\'', '-', '\u{2019}'], "")) || name.contains(['\'', '-', '\u{2019}']) { cx.note("The census counts names without hyphens and apostrophes") }
    Ok(Out::Done(Expr::list(v)))
}
pub fn both(cx: &mut Cx, a: &[Expr]) -> R {
    counted(cx, &a[0], true, true)
}
pub fn first(cx: &mut Cx, a: &[Expr]) -> R {
    counted(cx, &a[0], true, false)
}
pub fn last(cx: &mut Cx, a: &[Expr]) -> R {
    counted(cx, &a[0], false, true)
}
/// How many people would have a first name and a surname together if one said nothing about the other.
pub fn full(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].as_str().unwrap_or("");
    let (x, y) = t.split_once(' ').unwrap_or((t, ""));
    let (f, l) = (count(false), count(true));
    let find = |c: &Count, n: &str| c.at.get(plain(n).as_str()).map(|k| c.rows[*k].1[0] + c.rows[*k].1[1]);
    let (Some(p), Some(q)) = (find(f, x), find(l, y)) else {
        let (n, least, what) = if find(f, x).is_none() { (x, LEAST[0], "first name") } else { (y, LEAST[1], "surname") };
        return cx.refuse(No::Undefined, Say::raw(format!("{n} is no {what} of at least {least} people in the US census of 2020, so nothing can be estimated")));
    };
    let n = p as f64 * q as f64 / l.all[0] as f64;
    cite(cx, CENSUS, "US government work, public domain");
    if n < 10.0 { return cx.refuse(No::Undefined, Say::raw(format!("By chance alone fewer than 10 people in the United States would be called {t}, and such a small number cannot be estimated"))) }
    cx.note(Say::raw(format!("An estimate, and nobody has counted them: {p} people are called {x} and {q} {y} in the United States of 2020. If the first name said nothing about the surname, so many would have both. It does say something, because families choose names from their language, so the true number can be several times larger or smaller")));
    let step = 10f64.powi(n.log10().floor() as i32 - 1);
    Ok(Out::Done(Expr::list(vec![rule(format!("people called {t}, about"), Expr::from(((n / step).round() * step) as i64))])))
}
/// The most frequent names of the whole population.
pub fn common(cx: &mut Cx, a: &[Expr]) -> R {
    let (sex, n) = (a[0].as_str().unwrap_or("both"), many(cx, &a[1])?);
    let mut v: Vec<(&str, i64)> = count(false).rows.iter().map(|(n, [m, f])| (*n, match sex { "girls" => *f, "boys" => *m, _ => m + f })).collect();
    v.sort_by_key(|x| -x.1);
    cite(cx, CENSUS, "US government work, public domain");
    cx.note("Among people of all ages in the United States at the census of 2020. Children get other names than their grandparents did: ask for the most popular baby names of a year");
    Ok(Out::Done(Expr::list(v[..n].iter().map(|(n, k)| rule(capital(n), (*k).into())).collect())))
}
pub fn surnames(cx: &mut Cx, a: &[Expr]) -> R {
    let n = many(cx, &a[0])?;
    cite(cx, CENSUS, "US government work, public domain");
    cx.note("In the United States at the census of 2020");
    Ok(Out::Done(Expr::list(count(true).rows[..n].iter().map(|(n, k)| rule(capital(n), k[0].into())).collect())))
}
fn many(cx: &Cx, e: &Expr) -> R<usize> {
    match e.as_i64().filter(|n| (1..=1000).contains(n)) { Some(n) => Ok(n as usize), None => cx.refuse(No::Input, "Ask for 1 to 1000 names") }
}
fn year(cx: &Cx, e: &Expr) -> R<i64> {
    match e.as_i64() {
        Some(y) if (FIRST_YEAR..=LAST_YEAR).contains(&y) => Ok(y),
        _ => cx.refuse(No::Unsupported, "The free list of baby names goes from 1880 to 2017, and it is one of the United States"),
    }
}
fn births(cx: &mut Cx) {
    cite(cx, BIRTHS, "CC0 1.0");
    cx.note("Children born in the United States who got a number of the Social Security, which was rare before 1937");
}
/// The names that most children of a year got.
pub fn popular(cx: &mut Cx, a: &[Expr]) -> R {
    let (y, sex, n) = (year(cx, &a[0])?, a[1].as_str().unwrap_or("both"), many(cx, &a[2])?.min(200));
    let top = |girls: bool| {
        let mut v: Vec<_> = born().0.iter().filter(|b| b.girls == girls && b.at(y) > 0).map(|b| (b.name, b.at(y))).collect();
        v.sort_by_key(|x| -x.1);
        v.truncate(n);
        Expr::list(v.into_iter().map(|(n, k)| rule(n, k.into())).collect())
    };
    births(cx);
    Ok(Out::Done(match sex {
        "girls" => top(true),
        "boys" => top(false),
        _ => Expr::list(vec![rule(format!("girls born in {y}"), top(true)), rule(format!("boys born in {y}"), top(false))]),
    }))
}
fn none<T>(cx: &Cx, name: &str) -> R<T> {
    cx.refuse(No::Undefined, Say::raw(format!("{name} was never among the 250 most frequent names of a year in the United States, and only those are kept year by year")))
}
pub fn in_year(cx: &mut Cx, a: &[Expr]) -> R {
    let (name, y) = (a[0].as_str().unwrap_or(""), year(cx, &a[1])?);
    let v = sexes(&plain(name));
    if v.is_empty() { return none(cx, name) }
    births(cx);
    let one = |b: &Born| {
        let who = if b.girls { "girls" } else { "boys" };
        let n = b.at(y);
        let mut v = vec![rule(format!("{who} named {name} born in {y}"), n.into())];
        // Of a rarer name nobody knows here how many others were before it
        if n > 0 && b.rank(y) <= 250 { v.push(rule(format!("place among the {who}"), (b.rank(y) as i64).into())) }
        if n > 0 { v.push(rule(format!("one of the {who} in"), one_in(born().1[!b.girls as usize][(y - FIRST_YEAR) as usize], n).into())) }
        v
    };
    if v.iter().any(|b| b.at(y) == 0) { cx.note("0 stands for fewer than five children: so small a number is not published") }
    Ok(Out::Done(Expr::list(v.into_iter().flat_map(one).collect())))
}
/// The year in which most children got a name, and the one in which it stood highest among the others.
pub fn peak(cx: &mut Cx, a: &[Expr]) -> R {
    let name = a[0].as_str().unwrap_or("");
    let v = sexes(&plain(name));
    if v.is_empty() { return none(cx, name) }
    births(cx);
    let out = v.into_iter().flat_map(|b| {
        let who = if b.girls { "girls" } else { "boys" };
        let years = || b.first..b.first + b.n.len() as i64;
        let most = years().max_by_key(|y| (b.at(*y), -y)).unwrap_or(b.first);
        let (best, k) = years().filter(|y| b.at(*y) > 0).map(|y| (y, b.rank(y))).min_by_key(|x| (x.1, x.0)).unwrap_or((most, 0));
        [rule(format!("{who} named {name}, most in"), most.into()), rule(format!("so many {who} that year"), b.at(most).into()), rule(format!("highest place among the {who}, {}{} in", k, match k { 1 => "st", 2 => "nd", 3 => "rd", _ => "th" }), best.into())]
    }).collect();
    cx.note("The list ends in 2017, so a name that still becomes more frequent has its best year there");
    Ok(Out::Done(Expr::list(out)))
}
/// Children in every thousand of their sex who got a name, over the years.
pub fn history(cx: &mut Cx, a: &[Expr]) -> R {
    let name = a[0].as_str().unwrap_or("");
    let mut v = sexes(&plain(name));
    if v.is_empty() { return none(cx, name) }
    // A handful of boys called Emma is a line along the bottom
    let most = v.iter().flat_map(|b| b.n.iter()).max().copied().unwrap_or(1);
    v.retain(|b| b.n.iter().max().is_some_and(|m| m * 20 >= most));
    births(cx);
    let share = |b: &Born, y: i64| 1000.0 * b.at(y) as f64 / born().1[!b.girls as usize][(y - FIRST_YEAR) as usize].max(1) as f64;
    let (from, to) = (FIRST_YEAR as f64, LAST_YEAR as f64);
    let high = v.iter().flat_map(|b| (FIRST_YEAR..=LAST_YEAR).map(move |y| share(b, y))).fold(0.01, f64::max);
    let p10 = 10f64.powf((high / 4.0).log10().floor());
    let step = [1.0, 2.0, 5.0, 10.0].iter().map(|k| k * p10).find(|s| *s >= high / 5.0).unwrap_or(p10);
    let (w, h) = (to - from, high);
    let mut p = Picture::new([from - 0.13 * w, to + 0.04 * w], [-0.14 * h, h * (1.12 + 0.1 * v.len() as f64)]).option("stretch", Expr::sym("True"));
    let mut t = 0.0;
    while t <= high * 1.001 {
        p = p.line([[from, t], [to, t]], "faint", 1.0).text([from - 1.0, t], format!("{}", (t * 1000.0).round() / 1000.0), "dim", -1);
        t += step;
    }
    for y in (1880..=2017).step_by(20) {
        p = p.text([y as f64, -0.08 * h], y.to_string(), "dim", 0);
    }
    let mut said = vec![];
    for (k, b) in v.iter().enumerate() {
        let who = if b.girls { "girls" } else { "boys" };
        let colour = if b.girls { "series2" } else { "series1" };
        let at = h * (1.08 + 0.1 * k as f64);
        p = p.line((FIRST_YEAR..=LAST_YEAR).map(|y| [y as f64, share(b, y)]), colour, 2.5)
            .line([[from, at], [from + 0.05 * w, at]], colour, 3.0).text([from + 0.07 * w, at], format!("{name}, of every 1000 {who} born"), "ink", 1);
        let top = (FIRST_YEAR..=LAST_YEAR).max_by(|a, z| share(b, *a).total_cmp(&share(b, *z))).unwrap_or(FIRST_YEAR);
        said.push(format!("{:.1} of every 1000 {who} born in {top}, {:.1} in {LAST_YEAR}", share(b, top), share(b, LAST_YEAR)));
    }
    Ok(Out::Done(p.say(Say::raw(format!("The first name {name} in the United States: at most {}", said.join("; at most ")))).done()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_lists_are_in_order() {
        for (k, least) in LEAST.into_iter().enumerate() {
            let c = count(k == 1);
            let n: Vec<i64> = c.rows.iter().map(|r| r.1[0] + r.1[1]).collect();
            assert!(n.windows(2).all(|w| w[0] >= w[1]) && n[n.len() - 1] >= least && n.len() > 20_000 && c.at.len() == n.len());
            // The people of the census, less those whose name could not be read
            assert!((290_000_000..331_449_281).contains(&(c.all[0] + c.all[1])) && n.iter().sum::<i64>() < c.all[0] + c.all[1]);
        }
        let (v, all) = born();
        assert!(v.len() > 1500 && all.iter().all(|a| a.len() == 138) && v.iter().all(|b| b.first + b.n.len() as i64 <= LAST_YEAR + 1));
    }
}
