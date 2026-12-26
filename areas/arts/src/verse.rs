//! Forms and metres of poems. What a form is comes from its article in the English Wikipedia, read on 25 December 2026.
use crate::table::{list, rule};
use quod_area::{Cx, No, Out, R};
use quod_expr::Expr;

/// Name, other names, lines (0 for any number), syllables of each line, rhymes, one more sentence.
const FORMS: &[(&str, &[&str], i64, &str, &str, &str)] = &[
    ("sonnet", &["sonnets"], 14, "usually 10 in English", "several schemes", "Fourteen lines, in English mostly in iambic pentameter"),
    ("Shakespearean sonnet", &["english sonnet", "elizabethan sonnet"], 14, "10 each", "ABAB CDCD EFEF GG", "Three groups of four lines and two lines at the end"),
    ("Petrarchan sonnet", &["italian sonnet"], 14, "10 each in English", "ABBAABBA and often CDECDE or CDCDCD", "Eight lines and six, with a turn between them"),
    ("haiku", &["haikus"], 3, "5, 7, 5", "none", "17 sounds in Japanese, which are shorter than English syllables, so many English haiku have fewer"),
    ("tanka", &[], 5, "5, 7, 5, 7, 7", "none", "An older Japanese form than the haiku"),
    ("limerick", &["limericks"], 5, "about 9, 9, 6, 6, 9", "AABBA", "The third and the fourth line are shorter: two beats, and three in the others"),
    ("villanelle", &[], 19, "often 10 each in English", "ABA ABA ABA ABA ABA ABAA", "The first and the third line come back in turn, and both at the end"),
    ("sestina", &[], 39, "", "none; the same six words end the lines", "Six groups of six lines and three lines at the end"),
    ("terza rima", &[], 0, "11 in Italian, often 10 in English", "ABA BCB CDC and so on", "Dante wrote the Divine Comedy in it"),
    ("ottava rima", &[], 8, "10 each in English", "ABABABCC", "The lines are those of one stanza"),
    ("Spenserian stanza", &[], 9, "eight lines of 10 and one of 12", "ABABBCBCC", "Made by Edmund Spenser for The Faerie Queene"),
    ("ballad stanza", &["ballad", "common ballad"], 4, "8, 6, 8, 6", "ABCB", "The lines are those of one stanza"),
    ("triolet", &[], 8, "", "ABaAabAB", "Capital letters are lines that come back word for word"),
    ("clerihew", &[], 4, "irregular", "AABB", "A funny poem about a person who is named in the first line"),
    ("cinquain", &[], 5, "2, 4, 6, 8, 2", "none", "As Adelaide Crapsey wrote them"),
    ("couplet", &[], 2, "", "AA", "Two lines that rhyme"),
];
/// For the index: a text without one of these is none of this kind.
pub fn forms(f: &mut dyn FnMut(&str)) {
    FORMS.iter().for_each(|x| { f(x.0); x.1.iter().for_each(|n| f(n)) })
}
pub fn read_form(t: &str) -> Option<Expr> {
    let t = quod_area::fold(t);
    let t = ["a ", "an ", "the "].iter().fold(t.trim(), |t, w| t.strip_prefix(w).unwrap_or(t));
    FORMS.iter().find(|f| f.0.eq_ignore_ascii_case(t) || f.1.contains(&t)).map(|f| Expr::str(f.0))
}
pub fn is_form(e: &Expr) -> bool {
    FORMS.iter().any(|f| Some(f.0) == e.as_str())
}
pub fn form(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(f) = FORMS.iter().find(|f| Some(f.0) == a[0].as_str()) else { return cx.refuse(No::Input, "This needs a form of poem such as a sonnet") };
    let mut v = vec![rule("lines", if f.2 == 0 { Expr::str("any number, in groups of three") } else { Expr::from(f.2) })];
    if !f.3.is_empty() { v.push(rule("syllables", Expr::str(f.3))) }
    v.push(rule("rhymes", Expr::str(f.4)));
    cx.note(f.5);
    Ok(Out::Done(list(v)))
}
const FEET: [(&str, &str, &str, i64); 5] = [("iambic", "iamb", "da-DUM", 2), ("trochaic", "trochee", "DUM-da", 2), ("anapaestic", "anapaest", "da-da-DUM", 3), ("dactylic", "dactyl", "DUM-da-da", 3), ("spondaic", "spondee", "DUM-DUM", 2)];
const COUNTS: [&str; 8] = ["monometer", "dimeter", "trimeter", "tetrameter", "pentameter", "hexameter", "heptameter", "octameter"];
fn parts(t: &str) -> Option<(usize, Option<usize>)> {
    let t = quod_area::fold(t).replace("anapestic", "anapaestic").replace("anapest", "anapaest");
    let t = ["a ", "an ", "the "].iter().fold(t.trim(), |t, w| t.strip_prefix(w).unwrap_or(t));
    if let Some(k) = FEET.iter().position(|f| f.1 == t.trim_end_matches('s')) { return Some((k, None)) }
    let (foot, count) = t.split_once(' ')?;
    Some((FEET.iter().position(|f| f.0 == foot)?, Some(COUNTS.iter().position(|c| *c == count)?)))
}
/// For the index: a text without one of these is none of this kind.
pub fn feet(f: &mut dyn FnMut(&str)) {
    FEET.iter().flat_map(|x| [x.0, x.1]).chain(["anapest", "anapestic"]).for_each(f)
}
pub fn read_metre(t: &str) -> Option<Expr> {
    parts(t).map(|(f, c)| Expr::str(c.map_or(FEET[f].1.to_string(), |c| format!("{} {}", FEET[f].0, COUNTS[c]))))
}
pub fn is_metre(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| parts(t).is_some())
}
pub fn metre(cx: &mut Cx, a: &[Expr]) -> R {
    let Some((f, c)) = a[0].as_str().and_then(parts) else { return cx.refuse(No::Input, "This needs a metre such as iambic pentameter") };
    let (name, sound, long) = (FEET[f].1, FEET[f].2, FEET[f].3);
    let Some(c) = c else { cx.note("DUM is a stressed syllable, da one without stress"); return Ok(Out::Done(Expr::str(format!("a foot of {long} syllables: {sound}")))) };
    let n = c as i64 + 1;
    cx.note("DUM is a stressed syllable, da one without stress. Poets often change a foot, and leave out or add a syllable at the end");
    Ok(Out::Done(list([rule("feet in a line", Expr::from(n)), rule("syllables in a line", Expr::from(n * long)), rule("foot", Expr::str(name)), rule("sounds like", Expr::str(vec![sound; n as usize].join(" ")))])))
}
