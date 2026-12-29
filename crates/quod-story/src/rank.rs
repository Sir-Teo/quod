//! Who is the tallest: stories without a number, in which people or things are only put in order. Every sentence has to be a
//! comparison on the same scale, and the answer has to hold in every order that fits them.
use crate::judge::Found;
use crate::lex::{Kind, Sentence};
use crate::{Line, Outcome, Reading};

/// The more and the less of each scale
const SCALES: [(&str, &str); 13] = [("tall", "short"), ("old", "young"), ("heavy", "light"), ("fast", "slow"), ("big", "small"), ("large", "small"), ("long", "short"), ("high", "low"), ("strong", "weak"), ("rich", "poor"), ("wide", "narrow"), ("deep", "shallow"), ("expensive", "cheap")];
fn grown(w: &str, e: &str) -> String {
    if let Some(r) = w.strip_suffix('y') { return format!("{r}i{e}") }
    if w.ends_with('e') || w.ends_with("ow") { return format!("{}{e}", w.trim_end_matches('e')) }
    if ["big"].contains(&w) { return format!("{w}g{e}") }
    format!("{w}{e}")
}
/// The scale, and whether it is the more of it. `e`: the ending that is looked for
fn scales(w: &str, e: &str) -> Vec<(usize, bool)> {
    let is = |x: &str| if e.is_empty() { x == w } else { grown(x, e) == w };
    SCALES.iter().enumerate().flat_map(|(i, s)| [(is(s.0), (i, true)), (is(s.1), (i, false))]).filter(|x| x.0).map(|x| x.1).collect()
}
/// "Anna", "the red box": a name in the story
fn thing(w: &[&str]) -> Option<String> {
    let v = if w.first() == Some(&"the") { &w[1..] } else { w };
    (!v.is_empty() && v.len() <= 3 && v.iter().all(|x| x.chars().all(char::is_alphabetic)) && !v.iter().any(|x| "not and or but than as is was he she it they his her him them the a an also even much far still both nobody everybody only no neither".split(' ').any(|y| y == *x))).then(|| v.join(" "))
}
/// What one sentence says: the greater one, the smaller one, and the scales it can be on
fn compared(w: &[&str]) -> Option<(String, String, Vec<(usize, bool)>)> {
    let i = w.iter().position(|x| ["is", "was"].contains(x))?;
    let a = thing(&w[..i])?;
    let rest = &w[i + 1..];
    let (not, rest) = if rest.first() == Some(&"not") { (true, &rest[1..]) } else { (false, rest) };
    match rest {
        // "not as old as Ben" is younger than Ben
        ["as" | "so", x, "as", b @ ..] if not => Some((a, thing(b)?, scales(x, "").into_iter().map(|s| (s.0, !s.1)).collect())),
        [x, "than", b @ ..] if !not => Some((a, thing(b)?, scales(x, "er"))),
        ["more" | "less", x, "than", b @ ..] if !not => { let less = rest[0] == "less"; Some((a, thing(b)?, scales(x, "").into_iter().map(|s| (s.0, s.1 != less)).collect())) }
        _ => None,
    }
}
#[derive(PartialEq)]
enum Asked { End(Vec<(usize, bool)>), Middle }
fn asked(w: &[&str]) -> Option<Asked> {
    match w {
        ["who" | "which", "is" | "was", "in", "the", "middle"] => Some(Asked::Middle),
        ["who" | "which", "is" | "was", "the", x] => { let s = scales(x, "est"); (!s.is_empty()).then_some(Asked::End(s)) }
        ["who" | "which", "is" | "was", "the", "most" | "least", x] => { let least = w[3] == "least"; let s: Vec<_> = scales(x, "").into_iter().map(|s| (s.0, s.1 != least)).collect(); (!s.is_empty()).then_some(Asked::End(s)) }
        _ => None,
    }
}
/// None: this is no such story
pub fn read(all: &[Sentence]) -> Option<Outcome> {
    let (last, told) = all.split_last()?;
    if !last.asks || told.len() < 2 || told.iter().any(|s| s.asks) || all.iter().flat_map(|s| &s.toks).any(|t| t.k != Kind::Word) { return None }
    let words = |s: &Sentence| s.toks.iter().map(|t| t.w.clone()).collect::<Vec<String>>();
    let q = words(last);
    let ask = asked(&q.iter().map(String::as_str).collect::<Vec<_>>())?;
    let mut said = vec![];
    for s in told { let w = words(s); said.push(compared(&w.iter().map(String::as_str).collect::<Vec<_>>())?) }
    // One scale for all of them; "short" belongs to "tall" and to "long"
    let on = |k: usize, v: &[(usize, bool)]| v.iter().find(|x| x.0 == k).map(|x| x.1);
    let k = (0..SCALES.len()).find(|k| said.iter().all(|s| on(*k, &s.2).is_some()) && match &ask { Asked::End(v) => on(*k, v).is_some(), Asked::Middle => true })?;
    let mut names: Vec<String> = vec![];
    let mut raw: Vec<String> = vec![];
    for (s, t) in said.iter().zip(told) { for n in [&s.0, &s.1] { if !names.contains(n) {
        names.push(n.clone());
        let first = n.split(' ').next().unwrap_or("");
        let at = t.toks.iter().position(|t| t.w == first)?;
        let r = t.toks[at..at + n.split(' ').count()].iter().map(|t| t.raw.as_str()).collect::<Vec<_>>().join(" ");
        raw.push(if t.toks[at].cap { r } else { format!("the {r}") });
    } } }
    let n = names.len();
    let id = |x: &str| names.iter().position(|y| y == x);
    // above[a][b]: a has more than b
    let mut above = vec![vec![false; n]; n];
    for s in &said { let (a, b) = (id(&s.0)?, id(&s.1)?); if on(k, &s.2)? { above[a][b] = true } else { above[b][a] = true } }
    for c in 0..n { for a in 0..n { for b in 0..n { if above[a][c] && above[c][b] { above[a][b] = true } } } }
    let (more, less) = SCALES[k];
    let lines = |found| Reading { lines: told.iter().zip(&said).map(|(t, s)| Line { sentence: t.text.clone(), read: vec![{ let (a, b) = (id(&s.0).map_or("", |i| &raw[i]), id(&s.1).map_or("", |i| &raw[i])); if on(k, &s.2) == Some(true) { format!("{a} is above {b} ({more} over {less})") } else { format!("{b} is above {a} ({more} over {less})") } }] }).chain([Line { sentence: last.text.clone(), read: vec!["the question: a place in this order".into()] }]).collect(), found };
    if (0..n).any(|a| above[a][a]) { return Some(Outcome::Clash("each of them would have to be above the other".into(), lines(None))) }
    let hit = (0..n).find(|a| match &ask {
        Asked::End(v) => (0..n).all(|b| b == *a || if on(k, v) == Some(true) { above[*a][b] } else { above[b][*a] }),
        Asked::Middle => n % 2 == 1 && (0..n).filter(|b| above[*a][*b]).count() == n / 2 && (0..n).filter(|b| above[*b][*a]).count() == n / 2,
    });
    let Some(a) = hit else { return Some(Outcome::Open("who stands there differs between the orders that fit the story".into(), lines(None))) };
    let mut steps = vec![];
    for b in (0..n).filter(|b| *b != a) { steps.push(if above[a][b] { format!("{} is above {}", raw[a], raw[b]) } else { format!("{} is above {}", raw[b], raw[a]) }) }
    Some(Outcome::Answer(lines(Some(Found { text: vec![raw[a].clone()], values: vec![], steps, assumed: vec![], loose: vec![] }))))
}
#[cfg(test)]
mod tests {
    use super::*;
    fn said(t: &str) -> String {
        match read(&crate::lex::sentences(t)) { Some(Outcome::Answer(r)) => r.found.map_or(String::new(), |f| f.text[0].clone()), Some(Outcome::Open(..)) => "open".into(), Some(Outcome::Clash(..)) => "clash".into(), _ => "none".into() }
    }
    #[test]
    fn orders() {
        for (t, want) in [
            ("Mia is taller than Leo. Leo is shorter than Pia. Who is the shortest?", "Leo"),
            ("Mia is taller than Leo. Leo is shorter than Pia. Who is the tallest?", "open"),
            ("Mia is not as old as Leo. Leo is not as old as Pia. Who is the oldest?", "Pia"),
            ("Mia is faster than Leo. Pia is faster than Mia. Who is in the middle?", "Mia"),
            ("The red box is heavier than the blue box. The green box is lighter than the blue box. Which is the lightest?", "the green box"),
            ("Mia is taller than Leo. Leo is taller than Mia. Who is the tallest?", "clash"),
            ("Mia is taller than Leo. Leo is older than Pia. Who is the oldest?", "none"),
            ("Mia is not taller than Leo. Leo is taller than Pia. Who is the tallest?", "none"),
            ("Mia is as tall as Leo. Leo is taller than Pia. Who is the tallest?", "none"),
        ] { assert_eq!(said(t), want, "{t}") }
    }
}
