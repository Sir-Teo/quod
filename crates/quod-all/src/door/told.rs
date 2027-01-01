//! What a name of the language means: `?Factor`, "what does Factor do", "help NIntegrate". The page is the one of the
//! documentation in short, with its examples worked out.
use crate::docs::{sheet::{pictures, sheet}, State};
use quod_ask::{Answer, Body, Card, Grade, Link, Page, Problem, Reading, Row};
use quod_host::{page, System};

/// Words in front of a name and behind it. Where the first says so, a name may be typed without its capital letter.
const ASKED: [(bool, &str, &str); 17] = [
    (true, "what does the function ", " do"), (true, "what does the ", " function do"), (true, "what does the ", " command do"), (true, "what does ", " do"), (true, "what is the function ", ""),
    (true, "how do i use the function ", ""), (true, "how do i use the ", " function"), (false, "how do i use ", ""), (false, "how to use ", ""), (false, "how does ", " work"), (false, "what is ", " for"),
    (false, "syntax of ", ""), (false, "usage of ", ""), (false, "options of ", ""), (false, "help on ", ""), (false, "help ", ""), (false, "doc ", ""),
];
/// The name that is asked about, as it is written in the language.
pub fn name(s: &System, text: &str) -> Option<String> {
    let t = text.trim();
    let word = |w: &str| w.starts_with(|c: char| c.is_ascii_alphabetic() || c == '$') && w.chars().skip(1).all(|c| c.is_ascii_alphanumeric());
    let known = |w: &str| sheet(s, w).is_some();
    if let Some(w) = t.strip_prefix("??").or_else(|| t.strip_prefix('?')) {
        // ?ab*e and ?f look for words
        return Some(w.trim()).filter(|w| word(w) && w.starts_with(|c: char| c.is_ascii_uppercase() || c == '$') && known(w)).map(String::from);
    }
    let t = t.trim_end_matches(['?', '.', ' ']);
    if t.len() > 80 { return None }
    ASKED.iter().find_map(|(any, before, behind)| {
        let w = t.get(..before.len()).filter(|h| h.eq_ignore_ascii_case(before)).map(|_| &t[before.len()..])?.strip_suffix(behind)?.trim();
        let w = w.strip_suffix("[]").unwrap_or(w);
        if !word(w) || w.len() < 2 && !matches!(w, "D" | "N") { return None }
        if w.starts_with(|c: char| c.is_ascii_uppercase() || c == '$') { return known(w).then(|| w.into()) }
        // "what does factor do"
        let grown = w[..1].to_ascii_uppercase() + &w[1..];
        any.then_some(grown).filter(|w| known(w))
    })
}
/// What is known about it, and examples with what they give.
pub fn page(s: &System, text: &str) -> Option<Page> {
    let h = sheet(s, &name(s, text)?)?;
    let plain = |t: &str| t.replace(['«', '»'], "");
    let first = plain(&h.lede);
    let say = |t: String| if t.ends_with(['.', '!', '?']) { t } else { format!("{t}.") };
    let mut p = Page { reading: Reading { area: "Documentation", text: format!("what {} does", h.name), ..Reading::default() }, ..Page::of(text) };
    let off = match h.state { State::Works => "", State::Planned => "It is planned and cannot be computed yet", State::Off(_) => "It is off until somebody who knows the subject has read it" };
    if !off.is_empty() {
        p.problem = Some(Problem { message: format!("{}: {} {off}.", h.name, say(first)), word: None, nearest: vec![] });
        return Some(p);
    }
    p.answer = Some(Answer { title: h.name.into(), lines: vec![say(first).into()], value: None, decimal: None, unit: None, grade: Grade::NO_CLAIM, reason: "From the documentation of Quod".into(), conditions: vec![] });
    if !h.calls.is_empty() {
        p.cards.push(Card::new("calls", "How it is called", Body::Table { head: vec!["Call".into(), "What it does".into()], rows: h.calls.iter().take(8).map(|(c, t)| vec![plain(c), plain(t)]).collect() }));
    }
    // A picture is looked at on a page of its own
    let draws = pictures(&s.reader.table).contains(&h.name);
    let (mut rows, mut links) = (vec![], vec![]);
    for e in h.examples.iter().filter(|e| !e.refused).take(4) {
        let q = plain(&e.text);
        let r = (!draws).then(|| quod_expr::parse(&q).ok()).flatten().map(|x| s.kernel().answer(&x, page::limits(20_000_000)));
        match r.as_ref().and_then(|r| Some((r.value().ok()?, r.grade()))) {
            Some((v, g)) if !v.any(&mut |t| matches!(t.head_name(), Some("Graphics" | "Graphics3D" | "Drawing" | "Failure"))) && !v.text(120).1 => rows.push(Row { label: q.clone(), value: v.into(), grade: Grade::of(g), query: Some(q) }),
            _ => links.push(Link::new(q.clone(), q)),
        }
    }
    links.extend(h.ask.iter().take(3).map(|(_, q)| Link::new(q.clone(), q.clone())));
    if !rows.is_empty() { p.cards.push(Card::new("examples", "Examples", Body::Rows(rows))) }
    if !links.is_empty() { p.cards.push(Card::new("try", "To try", Body::Links(links))) }
    let options: Vec<&str> = h.forms.iter().flat_map(|f| f.params.iter().filter(|p| p.option).map(|p| p.name)).chain(h.options.iter().copied()).fold(vec![], |mut v, o| { if !v.contains(&o) { v.push(o) } v });
    if !options.is_empty() { p.cards.push(Card::new("options", "Options", Body::Notes(vec![options.join(", ")]))) }
    Some(p)
}
/// `\[Alpha]` is the character α, and "A u {} = A" means a union. Nothing if the text is as it should be.
pub fn characters(text: &str) -> Option<String> {
    if text.contains("\\[") { return quod_expr::characters(text) }
    let parts: Vec<&str> = text.split_whitespace().collect();
    let set = |w: &&str| matches!(w.trim_matches(['(', ')']), "{}" | "=") || w.trim_matches(['(', ')']).len() == 1 && w.trim_matches(['(', ')']).as_bytes()[0].is_ascii_uppercase();
    let joins = |w: &&str| matches!(*w, "u" | "U" | "n");
    let (k, all) = (parts.iter().filter(|w| joins(w)).count(), parts.iter().all(|w| set(w) || joins(w)));
    (all && k > 0 && parts.iter().any(|w| w.contains("{}")) && parts.contains(&"=")).then(|| parts.iter().map(|w| match *w { "u" | "U" => "∪", "n" => "∩", w => w }).collect::<Vec<_>>().join(" "))
}
#[test]
fn names_that_are_asked_about() {
    let s = crate::shared();
    for (q, n) in [("?Factor", "Factor"), ("??Plot", "Plot"), ("what does Factor do", "Factor"), ("What does factor do?", "Factor"), ("how do I use NIntegrate", "NIntegrate"), ("what does the Sort function do", "Sort"), ("help Accumulate", "Accumulate"), ("what is Map for?", "Map")] {
        assert_eq!(name(s, q).as_deref(), Some(n), "{q}");
    }
    for q in ["?f", "?Plot*", "?factor", "what does aspirin do", "how does gravity work", "help me", "what is love", "what is x for", "how to use a compass", "?Nobodyknows"] {
        assert_eq!(name(s, q), None, "{q}");
    }
}
#[test]
fn characters_by_their_names() {
    assert_eq!(characters("\\[Alpha]^2 + 1").as_deref(), Some("α^2 + 1"));
    assert_eq!(characters("\"\\[Alpha]\""), None);
    assert_eq!(characters("\\[Nosuchthing]"), None);
    assert_eq!(characters("A u {} = A").as_deref(), Some("A ∪ {} = A"));
    assert_eq!(characters("A n {} = {}").as_deref(), Some("A ∩ {} = {}"));
    assert_eq!((characters("A u B = B u A"), characters("a u {} = a"), characters("x = 2")), (None, None, None));
}
