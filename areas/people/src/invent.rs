//! Who invented or found something. Few inventions have one inventor, so the answer names the others too.
use crate::table::{cite, person, rule};
use quod_area::{fold, pack, Cx, No, Out, Pack, Say, R};
use quod_expr::Expr;

static THINGS: Pack = pack!("inventions.txt");
/// Who did something first, as it is said after "the first person", with the note that a careful answer needs.
static FIRSTS: Pack = pack!("firsts.txt");
const SEEN: &str = "Written for this table and compared with the articles of Wikipedia on 25 December 2026";
const CLAIM: &str = "Written for this table and compared with Wikidata, December 2026";

fn rows() -> impl Iterator<Item = [&'static str; 4]> {
    split(&THINGS)
}
fn split(t: &'static Pack) -> impl Iterator<Item = [&'static str; 4]> {
    t.text().lines().filter_map(|l| l.split('\t').collect::<Vec<_>>().try_into().ok())
}
pub fn inventor(cx: &mut Cx, a: &[Expr]) -> R {
    let t = fold(a[0].as_str().unwrap_or(""));
    let t = t.trim().trim_end_matches('?').trim();
    let t = ["the ", "a ", "an "].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(t);
    let one = t.strip_suffix('s').unwrap_or(t);
    let Some([_, who, when, note]) = rows().find(|r| r[0].split('|').any(|n| n == t || n == one)) else {
        return cx.refuse(No::Undefined, Say::raw(format!("\"{t}\" is not among the {} inventions and discoveries whose history is written down here", rows().count())));
    };
    cite(cx, CLAIM);
    if !note.is_empty() { cx.note(Say::raw(note.into())) }
    Ok(Out::Done(if who.is_empty() { Expr::str("no single person") } else { Expr::list(vec![rule(who, Expr::str(when))]) }))
}
/// `first person on the moon`, `first woman in space`, `first to climb mount everest`: only what speaks of one of these things,
/// so that the first president stays with the offices. The list itself is read when the answer is looked up.
pub fn read_feat(t: &str) -> Option<Expr> {
    let t = fold(t);
    let t = t.trim().trim_end_matches('?').trim();
    let t = t.strip_prefix("the ").unwrap_or(t);
    let t = ["person who ", "person ", "human being ", "human ", "man who ", "people ", "one "].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(t);
    let past = [("walked ", "to walk "), ("landed ", "to land "), ("went ", "to go "), ("climbed ", "to climb "), ("reached ", "to reach "), ("flew ", "to fly "), ("sailed ", "to sail "), ("ran ", "to run "), ("swam ", "to swim ")];
    let t = past.iter().find_map(|(a, b)| t.strip_prefix(a).map(|r| format!("{b}{r}"))).unwrap_or(t.into());
    Some(Expr::str(t)).filter(is_feat)
}
pub fn is_feat(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| t.len() < 80 && ["moon", "space", "everest", "south pole", "around the world", "circumnavigate", "atlantic", " mile", "english channel", "the channel", "astronaut", "cosmonaut", "orbit the earth"].iter().any(|w| t.contains(w)))
}
pub fn first(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].as_str().unwrap_or("");
    let Some([_, who, when, note]) = split(&FIRSTS).find(|r| r[0].split('|').any(|n| n == t)) else { return cx.refuse(No::Undefined, Say::raw(format!("Who was the first {t} is not in the short list here"))) };
    cite(cx, SEEN);
    cx.note(Say::raw(note.into()));
    Ok(Out::Done(Expr::list(vec![rule(who, Expr::str(when))])))
}
pub fn by(cx: &mut Cx, a: &[Expr]) -> R {
    let p = person(cx, &a[0])?;
    let v: Vec<_> = rows().filter(|r| r[1].contains(p.key)).map(|r| rule(r[0].split('|').next().unwrap_or(""), Expr::str(r[2]))).collect();
    if v.is_empty() { return cx.refuse(No::Undefined, Say::raw(format!("The short list of inventions and discoveries here has nothing by {}. That does not mean that there is nothing", p.key))) }
    cite(cx, CLAIM);
    cx.note("Only what is in the short list of inventions and discoveries here");
    Ok(Out::Done(Expr::list(v)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_line_has_four_fields_and_a_name_of_its_own() {
        for list in [&THINGS, &FIRSTS] {
            let mut names: Vec<_> = split(list).flat_map(|r| r[0].split('|')).collect();
            assert!(split(list).count() == list.text().lines().count() && names.iter().all(|n| fold(n) == *n));
            let n = names.len();
            names.sort_unstable();
            names.dedup();
            assert_eq!(n, names.len());
        }
    }
}
