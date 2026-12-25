//! How many people speak a language.
use crate::base::*;
use quod_area::{pack, say, Cx, No, Pack, R};
use quod_expr::Expr;

static TONGUES: Pack = pack!("tongues.txt");
pub fn read(t: &str) -> Option<Expr> {
    let p = plain(t);
    let bad = ["what", "which", "language", "languages", "people", "how", "many", "in", "the", "a", "two", "more", "most", "with", "about", "to", "of", "at", "it"];
    let p = p.trim_end_matches(" language").to_string();
    (p.len() > 1 && p.split(' ').count() < 4 && !p.split(' ').any(|w| bad.contains(&w)) && p.chars().all(|c| c.is_alphabetic() || c == ' ')).then(|| Expr::str(&p))
}
pub fn is(e: &Expr) -> bool { e.as_str().is_some_and(|t| t.chars().any(char::is_alphabetic)) }
/// Names, people, countries, and whether these are the ones where it is official or widely spoken.
fn one(cx: &mut Cx, e: &Expr) -> R<(&'static str, [&'static str; 11])> {
    let t = plain(arg(e));
    let Some(r) = rows(&TONGUES).find(|r| r[0].split('|').any(|n| plain(n) == t)) else { return cx.refuse(No::Input, say!("There is no figure for the language {e} in the table here", e)) };
    cited(cx);
    Ok((r[0].split('|').next().unwrap_or(""), r))
}
fn cited(cx: &mut Cx) {
    source(cx, "Unicode CLDR 49", "languages and people of countries, copyright Unicode, Inc.", "Unicode License v3");
}
const ROUGH: &str = "An estimate of all who can speak it, as their first language or a later one, added up over the countries. Such figures differ by a third or more from one source to another";
pub fn speakers(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, r) = one(cx, &a[0])?;
    if r[1].is_empty() { return cx.refuse(No::Unsupported, say!("The counts of people who speak {n} are too far from each other to give one here", n)) }
    cx.note(ROUGH);
    if n == "Chinese" { cx.note("Mandarin, by nearly all who read and write Chinese; Cantonese, Wu and others are listed on their own") }
    done(number(r[1]))
}
pub fn lands(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, r) = one(cx, &a[0])?;
    let v: Vec<Expr> = r[2].split(' ').filter_map(|c| Some(Expr::str(land(c)?.0))).collect();
    cx.note(if r[3].is_empty() { say!("The country with the most people who speak {n}. It is spoken elsewhere too", n) } else { say!("Countries and territories where {n} is an official language or widely spoken, roughly in the order of how many speak it there. People speak it elsewhere too", n) });
    done(Expr::list(v))
}
pub fn most(cx: &mut Cx, a: &[Expr]) -> R {
    let n = count(cx, &a[0], 10)?;
    cited(cx);
    cx.note(ROUGH);
    done(Expr::list(rows(&TONGUES).filter(|r| !r[1].is_empty()).take(n).map(|r| rule(r[0].split('|').next().unwrap_or(""), number(r[1]))).collect()))
}
