//! What all files here need: rows of the tables, names, countries, sources.
use quod_area::unit::{exact, quantity};
use quod_area::{fold, pack, say, Cx, No, Out, Pack, R};
use quod_expr::{Expr, Source};
use std::sync::Arc;

static LANDS: Pack = pack!("lands.txt");

pub fn done(e: Expr) -> R {
    Ok(Out::Done(e))
}
pub fn text(t: impl AsRef<str>) -> R {
    done(Expr::str(t.as_ref()))
}
pub fn rule(name: impl AsRef<str>, v: Expr) -> Expr {
    Expr::call("Rule", vec![Expr::str(name.as_ref()), v])
}
pub fn texts<T: AsRef<str>>(v: impl IntoIterator<Item = T>) -> Expr {
    Expr::list(v.into_iter().map(|t| Expr::str(t.as_ref())).collect())
}
/// What a name that stands alone becomes: the call that tells what is known, and the list that it gives. `second` is the rule
/// that stands behind the name in this list, so that no other list is taken for one.
pub fn is_told(e: &Expr, call: &str, second: &[&str]) -> bool {
    let key = |k: usize| Some(e.args().get(k)?.args_of("Rule")?[0].as_str()?.to_string());
    e.args_of(call).is_some() || e.is_list() && key(0).as_deref() == Some("name") && key(1).is_some_and(|k| second.contains(&k.as_str()))
}
pub fn said_told(e: &Expr) -> String {
    let first = e.args().first();
    first.and_then(|a| a.as_str().or_else(|| a.args_of("Rule")?[1].as_str())).unwrap_or("").into()
}
pub fn number(t: &str) -> Expr {
    exact(t).unwrap_or(Expr::null())
}
pub fn sized(t: &str, unit: &str) -> Expr {
    quantity(number(t), unit)
}
/// The rows of a table without its first line, which names the source.
pub fn rows(p: &Pack) -> impl Iterator<Item = [&'static str; 11]> + Clone {
    p.text().lines().skip(1).map(|l| { let mut c = l.split('\t'); std::array::from_fn(|_| c.next().unwrap_or("")) })
}
pub fn plain(t: &str) -> String {
    let t = fold(t).replace('&', " and ").replace(['\'', '\u{2019}'], "").replace(['-', '\u{2013}', '.', ',', '/', '(', ')', '"'], " ");
    let w: Vec<&str> = t.split_whitespace().collect();
    w.join(" ").strip_prefix("the ").map(String::from).unwrap_or_else(|| w.join(" "))
}
pub fn source(cx: &mut Cx, who: &str, what: &str, licence: &str) {
    let mut s = Source::new(who, what);
    (s.licence, s.retrieved) = (licence.into(), "2026-12-25".into());
    cx.source(Arc::new(s));
}
/// "31 May 1911", "May 1911" or "1911", as exact as the table has it.
pub fn date(t: &str) -> String {
    let m = |k: &str| ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"].get(k.parse::<usize>().unwrap_or(0).wrapping_sub(1)).copied().unwrap_or("");
    match t.split('-').collect::<Vec<_>>()[..] {
        [y, k, d] => format!("{} {} {y}", d.trim_start_matches('0'), m(k)),
        [y, k] => format!("{} {y}", m(k)),
        _ => t.into(),
    }
}
/// Name and continent of a country by its two letters.
pub fn land(code: &str) -> Option<(&'static str, &'static str)> {
    rows(&LANDS).find(|r| r[0] == code).map(|r| (r[1], r[2]))
}
/// The two letters and the name of a country that was typed; the names belong to another part of the program.
pub fn country(cx: &mut Cx, name: &str) -> R<Option<(String, String)>> {
    let v = cx.value(&Expr::call("CountryPosition", vec![Expr::str(name)]))?;
    Ok(match v.args_of("List") { Some([n, c, ..]) => n.as_str().zip(c.as_str()).map(|(n, c)| (c.into(), n.into())), _ => None })
}
pub fn the(n: &str) -> String {
    if ["United ", "Netherlands", "Philippines", "Bahamas", "Czech R", "Maldives", "DR ", "Republic ", "Dominican R", "Central "].iter().any(|w| n.starts_with(w)) { format!("the {n}") } else { n.into() }
}
/// How many were asked for, between 1 and `most`.
pub fn count(cx: &mut Cx, e: &Expr, most: i64) -> R<usize> {
    match e.as_i64().filter(|n| (1..=most).contains(n)) { Some(n) => Ok(n as usize), None => cx.refuse(No::Input, say!("Ask for 1 to {most} of them", most)) }
}
pub fn arg(e: &Expr) -> &str {
    e.as_str().unwrap_or("")
}
/// Words like "second", "3rd", "five" in "the five largest states": which place, or how many.
pub enum Many { Nth(i64), Count(i64) }
pub fn many(w: &str) -> Option<Many> {
    const NTH: [&str; 10] = ["first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth"];
    const NUMBERS: [&str; 10] = ["one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten"];
    if let Some(n) = NTH.iter().position(|n| *n == w) { return Some(Many::Nth(n as i64 + 1)) }
    if let Some(n) = NUMBERS.iter().position(|n| *n == w) { return Some(Many::Count(n as i64 + 1)) }
    if let Some(n) = ["st", "nd", "rd", "th"].iter().find_map(|e| w.strip_suffix(e)).and_then(|n| n.parse().ok()) { return Some(Many::Nth(n)) }
    w.parse().ok().map(Many::Count)
}
/// The words of such a question without those in front that say nothing.
pub fn asked(t: &str) -> Vec<String> {
    let mut w: Vec<String> = plain(t.trim_end_matches(['?', '.', '!'])).split(' ').map(String::from).collect();
    while w.first().is_some_and(|x| matches!(x.as_str(), "what" | "which" | "whats" | "is" | "are" | "s" | "the" | "name" | "list" | "show" | "me" | "tell" | "were" | "top" | "of" | "a")) { w.remove(0); }
    w
}
