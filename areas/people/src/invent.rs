//! Who invented or found something. Few inventions have one inventor, so the answer names the others too.
use crate::table::{cite, person, rule};
use quod_area::{fold, pack, Cx, No, Out, Pack, Say, R};
use quod_expr::Expr;

static THINGS: Pack = pack!("inventions.txt");
const CLAIM: &str = "Written for this table and compared with Wikidata, December 2026";

fn rows() -> impl Iterator<Item = [&'static str; 4]> {
    THINGS.text().lines().filter_map(|l| l.split('\t').collect::<Vec<_>>().try_into().ok())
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
        let mut names: Vec<_> = rows().flat_map(|r| r[0].split('|')).collect();
        assert!(rows().count() == THINGS.text().lines().count() && names.iter().all(|n| fold(n) == *n));
        let n = names.len();
        names.sort_unstable();
        names.dedup();
        assert_eq!(n, names.len());
    }
}
