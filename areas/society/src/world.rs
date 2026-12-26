//! Figures of countries: the texts of `tools/build.py`, taken apart when somebody asks for it.
use quod_area::draw::Picture;
use quod_area::{fold, pack, unit, Cx, Pack, No, Out, Say, R};
use quod_expr::{Expr, Source};
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

pub struct Country {
    code: &'static str,
    pub names: Vec<&'static str>,
    continent: &'static str,
}
pub struct Series {
    code: &'static str,
    pub name: &'static str,
    unit: &'static str,
    pub words: &'static str,
    what: &'static str,
    source: &'static str,
}
/// Number of the country, first year, and the values from then on.
type Row = (usize, i64, &'static str);
impl Series {
    fn rows(&self) -> &'static [Row] {
        series().iter().position(|s| s.code == self.code).and_then(|k| figures().get(k)).map_or(&[], |r| r)
    }
    fn row(&self, c: usize) -> Option<(i64, Vec<Option<&'static str>>)> {
        self.rows().iter().find(|r| r.0 == c).map(|r| (r.1, r.2.split(',').map(|v| (!v.is_empty()).then_some(v)).collect()))
    }
    fn unit_after(&self) -> String {
        if self.unit.is_empty() { String::new() } else { format!(", {}", self.unit) }
    }
}
fn latest(r: &Row) -> (i64, &'static str) {
    (r.1 + r.2.matches(',').count() as i64, r.2.rsplit(',').next().unwrap_or(""))
}
/// The two sums of the World Bank stand behind the countries.
fn sum(c: &Country) -> bool {
    c.continent.is_empty()
}
fn names() -> &'static (Vec<Country>, Vec<Series>) {
    static ALL: OnceLock<(Vec<Country>, Vec<Series>)> = OnceLock::new();
    ALL.get_or_init(|| {
        let (mut c, mut s) = (vec![], vec![]);
        for l in include_str!("names.txt").lines() {
            match l.trim_start_matches('#').split('|').collect::<Vec<&'static str>>()[..] {
                [_, code, name, unit, words, what, source] => s.push(Series { code, name, unit, words, what, source }),
                [code, names, continent] => c.push(Country { code, names: names.split(',').collect(), continent }),
                _ => {}
            }
        }
        (c, s)
    })
}
/// The figures themselves, which only an answer needs. The page fetches them then; the names are always there.
static FIGURES: Pack = pack!("figures.txt");
fn figures() -> &'static [Vec<Row>] {
    static ALL: OnceLock<Vec<Vec<Row>>> = OnceLock::new();
    ALL.get_or_init(|| {
        let at: HashMap<&str, usize> = countries().iter().enumerate().map(|(i, c)| (c.code, i)).collect();
        let row = |l: &'static str| { let mut p = l.split(' '); Some((*at.get(p.next()?)?, p.next()?.parse().ok()?, p.next()?)) };
        FIGURES.text().split('#').skip(1).map(|b| b.lines().filter_map(row).collect()).collect()
    })
}
pub fn series() -> &'static [Series] {
    &names().1
}
pub fn countries() -> &'static [Country] {
    &names().0
}
fn plain(t: &str) -> String {
    let t = fold(t).replace(['-', '\u{2019}', '\''], " ");
    let t = t.trim().trim_end_matches(['?', '.']);
    t.strip_prefix("the ").unwrap_or(t).split_whitespace().collect::<Vec<_>>().join(" ")
}
fn index() -> &'static [HashMap<String, usize>; 2] {
    static BY: OnceLock<[HashMap<String, usize>; 2]> = OnceLock::new();
    BY.get_or_init(|| {
        let (mut c, mut s) = (HashMap::new(), HashMap::new());
        for (i, x) in countries().iter().enumerate() {
            x.names.iter().for_each(|n| _ = c.entry(plain(n)).or_insert(i));
        }
        // In small letters "us" is the word, but nobody asks for the exports of us
        for n in ["us", "usa", "u.s", "u.s.a", "america", "united states of america", "states"] {
            if let Some(i) = c.get("united states").copied() { c.insert(n.into(), i); }
        }
        for (i, x) in series().iter().enumerate() {
            std::iter::once(x.name).chain(x.words.split(',')).for_each(|n| _ = s.entry(plain(n)).or_insert(i));
        }
        [c, s]
    })
}
fn country(t: &str) -> Option<usize> {
    index()[0].get(&plain(t)).copied()
}
/// For the index: a text without one of these is none of this kind.
pub fn figure_names(f: &mut dyn FnMut(&str)) {
    series().iter().for_each(|x| x.words.split(',').chain([x.name]).for_each(&mut *f))
}
/// For the index: a text without one of these is none of this kind.
pub fn country_names(f: &mut dyn FnMut(&str)) {
    index()[0].keys().for_each(|n| f(n))
}
fn figure(t: &str) -> Option<usize> {
    index()[1].get(&plain(t)).copied()
}
fn name(c: usize) -> &'static str {
    countries()[c].names[0]
}
/// With the article that belongs to it, for a sentence.
fn the(c: usize) -> String {
    let n = name(c);
    let the = ["United", "Netherlands", "Philippines", "Bahamas", "Gambia", "Maldives", "Czech", "Democratic", "Republic", "Central", "European", "World"].iter().any(|w| n.starts_with(w)) || n.ends_with("Islands") || n.ends_with("Emirates");
    if the { format!("the {}", if n == "World" { "world" } else { n }) } else { n.into() }
}

// ---------- the kinds ----------

pub fn read_country(t: &str) -> Option<Expr> {
    country(t).map(|c| Expr::str(name(c)))
}
pub fn is_country(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| country(t).is_some())
}
pub fn read_figure(t: &str) -> Option<Expr> {
    figure(t).map(|s| Expr::str(series()[s].name))
}
pub fn is_figure(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| figure(t).is_some())
}
/// "France, Germany and Italy". A name with "and" in it stays together.
pub fn read_countries(t: &str) -> Option<Expr> {
    let mut v: Vec<String> = vec![format!(" {} ", t.trim())];
    for cut in [",", " vs. ", " vs ", " versus ", " or ", " and ", " compared to ", " compared with ", " than "] {
        v = v.iter().flat_map(|p| if country(p).is_some() { vec![p.clone()] } else { p.split(cut).map(|x| format!(" {} ", x.trim())).collect() }).collect();
    }
    let v: Vec<usize> = v.iter().filter(|x| !x.trim().is_empty()).map(|x| country(x)).collect::<Option<_>>()?;
    (2..=12).contains(&v.len()).then(|| Expr::list(v.into_iter().map(|c| Expr::str(name(c))).collect()))
}
pub fn is_countries(e: &Expr) -> bool {
    e.is_list() && (2..=12).contains(&e.args().len()) && e.args().iter().all(is_country)
}
const PARTS: &[(&str, &str)] = &[("the world", ""), ("Africa", "Africa"), ("Asia", "Asia"), ("Europe", "Europe"), ("North America", "North America"), ("South America", "South America"), ("Oceania", "Oceania")];
fn part(t: &str) -> Option<&'static (&'static str, &'static str)> {
    let t = plain(t);
    PARTS.iter().find(|p| plain(p.0) == t || t == "earth" && p.1.is_empty())
}
pub fn read_part(t: &str) -> Option<Expr> {
    part(t).map(|p| Expr::str(p.0))
}
pub fn is_part(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| part(t).is_some())
}

/// "murder rate in brazil", "finland forest area 2010", "exports of france and italy": two names and perhaps a year. There is
/// no word of its own in it that a phrase could hold on to, so it is read as a whole.
pub fn read_question(t: &str) -> Option<Expr> {
    let t = plain(&t.replace("'s ", " ").replace("\u{2019}s ", " "));
    let mut w: Vec<&str> = t.split(' ').collect();
    if !(2..=40).contains(&w.len()) { return None }
    let mut year: Option<i64> = None;
    if let Some(k) = w.iter().rposition(|x| x.len() == 4 && x.parse::<i64>().is_ok_and(|y| (1900..=2100).contains(&y))) {
        year = w[k].parse().ok();
        w.remove(k);
        if k > 0 && w[k - 1] == "in" { w.remove(k - 1); }
    }
    let link = |x: &str| ["in", "of", "for", "between", "among", "the", "is", "are", "there"].contains(&x);
    for k in 1..w.len() {
        let (a, b) = (&w[..k], &w[k..]);
        // As much as belongs to neither name is cut from the inner ends
        let a = &a[..a.iter().rposition(|x| !link(x)).map_or(0, |i| i + 1)];
        let b = &b[b.iter().position(|x| !link(x)).unwrap_or(b.len())..];
        if a.is_empty() || b.is_empty() { continue }
        for (f, c) in [(a, b), (b, a)] {
            let (f, c) = (f.join(" "), c.join(" "));
            let Some(f) = read_figure(&f) else { continue };
            if let Some(p) = part(&c).filter(|p| !p.1.is_empty() && year.is_none()) { return Some(Expr::call("HighestCountries", vec![f, Expr::str(p.0)])) }
            if let Some(c) = read_country(&c) {
                return Some(Expr::call("CountryFigure", [f, c].into_iter().chain(year.map(Expr::from)).collect()));
            }
            if let Some(c) = read_countries(&c).filter(|_| year.is_none()) { return Some(Expr::call("CompareCountries", vec![f, c])) }
        }
    }
    // "murder rate in atlantis": the figure is there, and the answer says that the place is not
    let k = w.iter().position(|x| *x == "in")?;
    let place = w[k + 1..].join(" ");
    let word = !place.is_empty() && w.len() - k < 5 && place.chars().all(|c| c.is_alphabetic() || c == ' ');
    word.then(|| Some(Expr::call("CountryFigure", vec![read_figure(&w[..k].join(" "))?, Expr::str(place)])))?
}
/// The figure and the country of an answer: `{"exports of Italy, US$, 2024" -> 1}`.
fn spoken_of(e: &Expr) -> Option<(Expr, Expr)> {
    let ([r], true) = (e.args(), e.is_list()) else { return None };
    let (name, rest) = r.args_of("Rule")?.first()?.as_str()?.split_once(" of ")?;
    // "share of women of Italy"
    std::iter::successors(Some((name.to_string(), rest)), |(n, r)| r.split_once(" of ").map(|(a, b)| (format!("{n} of {a}"), b)))
        .find_map(|(n, r)| Some((read_figure(&n)?, read_country(r.split(", ").next()?)?)))
}
/// How the page repeats a question that was read as a whole.
pub fn said(e: &Expr) -> String {
    let text = |k: usize| e.args().get(k).map_or(String::new(), |c| if c.is_list() { c.args().iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(", ") } else { c.as_str().map_or_else(|| c.to_string(), String::from) });
    match e.head_name() {
        Some("CountryFigure") if e.args().len() == 3 => format!("{} of {} in {}", text(0), text(1), text(2)),
        Some("CountryFigure") => format!("{} of {}", text(0), text(1)),
        Some("CompareCountries") => format!("{}: {}", text(0), text(1)),
        Some("HighestCountries") => format!("countries of {} with the highest {}", text(1), text(0)),
        _ => e.args().iter().filter_map(|r| r.args_of("Rule")).map(|r| format!("{} = {}", r[0].as_str().unwrap_or(""), r[1].as_rat().map_or_else(|| r[1].to_string(), |x| x.to_f64().to_string()))).collect::<Vec<_>>().join("; "),
    }
}
pub fn is_answer(e: &Expr) -> bool {
    let place = |r: &Expr| r.args_of("Rule").and_then(|a| a[0].as_str()?.rsplit_once(", ")).is_some_and(|(c, y)| country(c).is_some() && y.len() == 4);
    e.args_of("CountryFigure").is_some() || e.args_of("CompareCountries").is_some() || e.args_of("HighestCountries").is_some() || spoken_of(e).is_some() || e.is_list() && !e.args().is_empty() && e.args().iter().all(place)
}
pub fn history_of(cx: &mut Cx, a: &[Expr]) -> R {
    match spoken_of(&a[0]) {
        Some((f, c)) => history(cx, &[f, c]),
        None => cx.refuse(No::Unsupported, "Quod keeps no years before the latest one for this figure"),
    }
}

// ---------- the answers ----------

fn rule(name: String, v: Expr) -> Expr {
    Expr::call("Rule", vec![Expr::str(name), v])
}
fn value(v: &str) -> Expr {
    unit::exact(v).unwrap_or(Expr::sym("Undefined"))
}
fn float(v: &str) -> f64 {
    v.parse().unwrap_or(f64::NAN)
}
fn grouped(x: f64) -> String {
    let (t, d) = (format!("{:.0}", x.abs()), x.abs() < 100.0 && x.fract() != 0.0);
    if d { return format!("{x}") }
    let c: Vec<char> = t.chars().collect();
    let s: String = c.iter().enumerate().flat_map(|(i, d)| if i > 0 && (c.len() - i).is_multiple_of(3) { vec![',', *d] } else { vec![*d] }).collect();
    format!("{}{s}", if x < 0.0 { "-" } else { "" })
}
fn cite(cx: &mut Cx, s: &Series) {
    let mut c = Source::new("World Bank, World Development Indicators, edition of 18 December 2026", format!("{} ({}), from: {}", s.name, s.code, s.source));
    c.licence = "CC BY 4.0".into();
    c.retrieved = "2026-12-24".into();
    cx.source(Arc::new(c));
    cx.note(Say::raw(format!("{}{}: {}", capital(s.name), s.unit_after(), s.what)));
    if s.what.contains("of the ILO") {
        cx.note("For countries without a survey the ILO fills in an estimate, so small differences between countries mean nothing");
    }
}
fn capital(t: &str) -> String {
    let mut c = t.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}
fn found<'e>(cx: &mut Cx, f: &'e Expr) -> R<&'static Series> {
    match f.as_str().and_then(figure) {
        Some(s) => Ok(&series()[s]),
        None => cx.refuse(No::Input, "Name a figure of a country, as in homicide rate, forest area or exports"),
    }
}
fn at(cx: &mut Cx, e: &Expr) -> R<usize> {
    match e.as_str().and_then(country) {
        Some(c) => Ok(c),
        None => cx.refuse(No::Input, "Name a country, as in Brazil"),
    }
}
/// Countries that can be compared: a figure of the last ten years. Highest first.
fn order(s: &'static Series, inside: &str) -> (Vec<Row>, usize, i64) {
    let new = s.rows().iter().map(|r| latest(r).0).max().unwrap_or(0);
    let here = |c: usize| !sum(&countries()[c]) && (inside.is_empty() || countries()[c].continent == inside);
    let mut v: Vec<_> = s.rows().iter().filter(|r| here(r.0)).map(|r| { let (y, x) = latest(r); (r.0, y, x) }).filter(|r| r.1 > new - 10).collect();
    v.sort_by(|a, b| float(b.2).total_cmp(&float(a.2)).then(a.0.cmp(&b.0)));
    (v, (0..countries().len()).filter(|c| here(*c)).count(), new - 9)
}
pub fn one(cx: &mut Cx, a: &[Expr]) -> R {
    let s = found(cx, &a[0])?;
    let c = at(cx, &a[1])?;
    let Some((first, v)) = s.row(c) else {
        return cx.refuse(No::Unsupported, Say::raw(format!("The World Bank has no figure of this kind for {} since 2000: {}", the(c), s.name)));
    };
    let last = first + v.len() as i64 - 1;
    let want = a[2].as_i64().filter(|y| *y != 0);
    let y = want.unwrap_or(last);
    let Some(Some(x)) = usize::try_from(y - first).ok().and_then(|k| v.get(k)).copied() else {
        let near = (0..v.len()).filter(|k| v[*k].is_some()).map(|k| first + k as i64).min_by_key(|k| (k - y).abs()).unwrap_or(last);
        return cx.refuse(No::Unsupported, Say::raw(if v.len() == 1 { format!("Only the latest year is kept for this figure: {last}") } else { format!("There is no figure for {} in {y}; the nearest year with one is {near}", the(c)) }));
    };
    cite(cx, s);
    if want.is_none() {
        let (all, n, since) = order(s, "");
        match all.iter().position(|r| r.0 == c) {
            Some(_) => {
                let above = all.iter().filter(|r| float(r.2) > float(x)).count();
                cx.note(Say::raw(format!("Place {} of {} countries, counted from the highest; {} of {n} have no figure since {since}", above + 1, all.len(), n - all.len())));
            }
            None if !sum(&countries()[c]) => cx.note(Say::raw(format!("There is nothing newer than {last} for {}", the(c)))),
            None => {}
        }
    }
    Ok(Out::Done(Expr::list(vec![rule(format!("{} of {}{}, {y}", s.name, name(c), s.unit_after()), value(x))])))
}
fn ranked(cx: &mut Cx, a: &[Expr], most: bool) -> R {
    let s = found(cx, &a[0])?;
    let Some(p) = a[1].as_str().and_then(part) else { return cx.refuse(No::Input, "Name a continent, or the world") };
    let Some(k) = a[2].as_i64().filter(|k| (1..=250).contains(k)) else { return cx.refuse(No::Input, "Ask for 1 to 250 countries") };
    let (mut v, n, since) = order(s, p.1);
    if v.is_empty() { return cx.refuse(No::Unsupported, "There is no country with a figure here") }
    if !most { v.sort_by(|a, b| float(a.2).total_cmp(&float(b.2)).then(a.0.cmp(&b.0))) }
    cite(cx, s);
    if ["%", "per ", " per "].iter().any(|w| s.unit.starts_with(w) || s.name.contains(w) || w.starts_with(' ') && s.unit.contains(w)) && !s.unit.starts_with("% a year") {
        cx.note("This compares shares and rates, so a small country can lead; it is not about totals");
    }
    let left = n - v.len();
    cx.note(Say::raw(format!("{} countries and territories compared, each with its latest year{}", v.len(), if left > 0 { format!("; {left} without a figure since {since} are left out") } else { String::new() })));
    // Whoever stands beside the last one shown with the same figure is named
    let k = (k as usize).min(v.len());
    let same = v[k..].iter().filter(|r| r.2 == v[k - 1].2).count();
    if same > 0 { cx.note(Say::raw(format!("{same} more have the same figure as the last one here"))) }
    Ok(Out::Done(Expr::list(v[..k].iter().map(|r| rule(format!("{}, {}", name(r.0), r.1), value(r.2))).collect())))
}
pub fn highest(cx: &mut Cx, a: &[Expr]) -> R {
    ranked(cx, a, true)
}
pub fn lowest(cx: &mut Cx, a: &[Expr]) -> R {
    ranked(cx, a, false)
}
pub fn compare(cx: &mut Cx, a: &[Expr]) -> R {
    let s = found(cx, &a[0])?;
    let mut v = vec![];
    let mut none = vec![];
    for e in a[1].args() {
        let c = at(cx, e)?;
        match s.rows().iter().find(|r| r.0 == c) {
            Some(r) => { let (y, x) = latest(r); v.push((c, y, x)) }
            None => none.push(the(c)),
        }
    }
    if v.is_empty() { return cx.refuse(No::Unsupported, "The World Bank has no figure of this kind for these countries") }
    v.sort_by(|a, b| float(b.2).total_cmp(&float(a.2)));
    cite(cx, s);
    if !none.is_empty() { cx.note(Say::raw(format!("There is no figure for {}", none.join(", ")))) }
    if v.iter().any(|r| r.1 != v[0].1) { cx.note("The years are not the same") }
    Ok(Out::Done(Expr::list(v.iter().map(|r| rule(format!("{}, {}", name(r.0), r.1), value(r.2))).collect())))
}
pub fn history(cx: &mut Cx, a: &[Expr]) -> R {
    let s = found(cx, &a[0])?;
    let mut lines = vec![];
    for e in if a[1].is_list() { a[1].args() } else { std::slice::from_ref(&a[1]) } {
        let c = at(cx, e)?;
        if let Some((first, v)) = s.row(c).filter(|r| r.1.iter().flatten().count() > 2) {
            lines.push((c, v.iter().enumerate().filter_map(|(k, x)| x.map(|x| [(first + k as i64) as f64, float(x)])).collect::<Vec<_>>()));
        }
    }
    if lines.is_empty() { return cx.refuse(No::Unsupported, "Quod keeps no years before the latest one for this figure") }
    cite(cx, s);
    let all = || lines.iter().flat_map(|l| &l.1);
    let (from, to) = all().fold((f64::MAX, f64::MIN), |r, p| (r.0.min(p[0]), r.1.max(p[0])));
    let (mut low, high) = all().fold((0f64, f64::MIN), |r, p| (r.0.min(p[1]), r.1.max(p[1])));
    // From nought, unless that would press everything into a flat line; then the axis says so
    let least = all().fold(f64::MAX, |r, p| r.min(p[1]));
    if low == 0.0 && least > 0.6 * high { low = least - (high - least).max(high * 0.02) * 0.3; cx.note("The scale does not begin at 0") }
    let (w, h) = (to - from, (high - low).max(1e-9));
    let step = nice(h / 4.0);
    let mut p = Picture::new([from - 0.16 * w, to + 0.04 * w], [low - 0.14 * h, high + (0.1 + 0.09 * lines.len() as f64) * h]).option("stretch", Expr::sym("True"));
    let mut t = (low / step).ceil() * step;
    while t <= high + 1e-9 * h {
        p = p.line([[from, t], [to, t]], "faint", 1.0).text([from - 0.01 * w, t], short(t, step), "dim", -1);
        t += step;
    }
    let years = nice((w / 5.0).max(1.0)).max(1.0);
    let mut y = (from / years).ceil() * years;
    while y <= to {
        p = p.line([[y, low], [y, low - 0.02 * h]], "dim", 1.0).text([y, low - 0.08 * h], format!("{y:.0}"), "dim", 0);
        y += years;
    }
    let mut said = vec![];
    for (k, (c, v)) in lines.iter().enumerate() {
        let colour = format!("series{}", k % 8 + 1);
        let (a, z) = (v[0], v[v.len() - 1]);
        p = p.line(v.iter().copied(), &colour, 2.5);
        let at = high + (0.1 + 0.09 * (lines.len() - 1 - k) as f64) * h;
        p = p.line([[from, at], [from + 0.05 * w, at]], &colour, 3.0).text([from + 0.07 * w, at], format!("{}{}", name(*c), if k == 0 { format!(": {}{}", s.name, s.unit_after()) } else { String::new() }), "ink", 1);
        said.push(format!("{}: {} in {:.0}, {} in {:.0}", name(*c), grouped(a[1]), a[0], grouped(z[1]), z[0]));
    }
    Ok(Out::Done(p.say(Say::raw(format!("{}{}. {}", capital(s.name), s.unit_after(), said.join("; ")))).done()))
}
/// 1, 2 or 5 with noughts: a step that people count in.
fn nice(x: f64) -> f64 {
    let p = 10f64.powf(x.log10().floor());
    [1.0, 2.0, 5.0, 10.0].iter().map(|k| k * p).find(|s| *s >= x * 0.999).unwrap_or(x)
}
fn short(x: f64, step: f64) -> String {
    for (n, w) in [(1e12, " tn"), (1e9, " bn"), (1e6, " m")] {
        if x.abs() >= n { return format!("{}{w}", (x / n * 100.0).round() / 100.0) }
    }
    if step >= 1.0 { grouped(x.round()) } else { format!("{:.*}", (-step.log10().floor()) as usize, x) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_two_texts_belong_together() {
        assert_eq!(series().len(), figures().len());
        assert!(figures().iter().all(|f| f.len() > 80 && f.iter().all(|r| r.2.split(',').all(|v| v.is_empty() || matches!(value(v).as_rat(), Some(x) if (x.to_f64() - float(v)).abs() <= 1e-9 * float(v).abs())))));
        let twice: Vec<_> = series().iter().enumerate().flat_map(|(i, s)| std::iter::once(s.name).chain(s.words.split(',')).map(move |n| (i, n))).filter(|(i, n)| figure(n) != Some(*i)).collect();
        assert!(twice.is_empty(), "{twice:?}");
        let lost: Vec<_> = countries().iter().enumerate().filter(|(i, c)| country(c.names[0]) != Some(*i)).map(|(_, c)| c.names[0]).collect();
        assert!(lost.is_empty(), "{lost:?}");
    }
}
