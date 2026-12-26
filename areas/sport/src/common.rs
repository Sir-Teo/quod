//! What all parts need: names, sources, sizes and lists.
use quod_area::{fold, unit, Cx, Say};
use quod_expr::{Expr, Source};
use std::sync::Arc;

/// Names by which a question is recognised, so they are with the program: `s` a sport, `c` a title, `t` a national team.
const NAMES: &str = include_str!("names.txt");
/// The day on which the tables were made. Titles and records change.
pub const DAY: &str = "25 December 2026";

pub fn source(cx: &mut Cx, who: &str, what: &str, licence: &str) {
    let mut s = Source::new(who, what);
    (s.licence, s.retrieved) = (licence.into(), "2026-12-25".into());
    cx.source(Arc::new(s));
}
pub fn wikidata(cx: &mut Cx, what: &str) {
    source(cx, "Wikidata", what, "CC0 1.0");
}
pub fn rule(a: impl Into<String>, b: Expr) -> Expr {
    Expr::call("Rule", vec![Expr::str(a.into()), b])
}
pub fn text(e: &Expr) -> &str {
    e.as_str().unwrap_or("")
}
pub fn note(cx: &mut Cx, t: impl Into<String>) {
    cx.note(Say::raw(t.into()));
}
/// `105 m` as a quantity, `5` as a number, and everything else, such as `68 to 70 cm`, as it is said.
pub fn value(t: &str) -> Expr {
    let (n, u) = t.split_once(' ').unwrap_or((t, ""));
    match unit::exact(n) {
        Some(n) if u.is_empty() || !u.contains(' ') && unit::unit(u).is_some() => unit::quantity(n, u),
        _ => Expr::str(t),
    }
}
/// Small letters, no accents, one kind of dash and apostrophe, no `the` in front.
pub fn plain(t: &str) -> String {
    let t = fold(t.trim().trim_end_matches('?')).replace(['\u{2019}', '\''], "").replace(['-', '\u{2013}', ',', '.'], " ");
    let w: Vec<&str> = t.split_whitespace().collect();
    w.strip_prefix(&["the"]).unwrap_or(&w).join(" ")
}
/// For the index: a text without one of these is none of this kind.
pub fn known(sort: char, f: &mut dyn FnMut(&str)) {
    NAMES.lines().filter_map(|l| l.strip_prefix(sort)?.strip_prefix(' ')).for_each(|l| l.split('|').for_each(&mut *f))
}
/// The first name of the line that has this one. A plural ending may be left on.
pub fn named(sort: char, t: &str) -> Option<&'static str> {
    let t = plain(t);
    let one = t.strip_suffix('s').unwrap_or(&t);
    NAMES.lines().filter_map(|l| l.strip_prefix(sort)?.strip_prefix(' ')).find(|l| l.split('|').any(|n| { let n = plain(n); n == t || n == one && one.len() > 3 })).and_then(|l| l.split('|').next())
}
pub fn is_named(sort: char, e: &Expr) -> bool {
    e.as_str().is_some_and(|t| NAMES.lines().filter_map(|l| l.strip_prefix(sort)?.strip_prefix(' ')).any(|l| l.split('|').next() == Some(t)))
}
/// `1 title`, `3 titles`
pub fn count(n: usize, one: &str) -> String {
    format!("{n} {one}{}", if n == 1 { "" } else { "s" })
}
/// `a, b and c`
pub fn and(v: &[String]) -> String {
    match v {
        [] => String::new(),
        [a] => a.clone(),
        [a @ .., z] => format!("{} and {z}", a.join(", ")),
    }
}
