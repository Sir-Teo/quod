//! Turns of speech for which the older readers have no rule. "Tom and his 3 friends share 24 sweets" is read by them as three who
//! share: the numbers fit, the unit fits, and the answer is wrong. `turns.txt` lists such turns by their words. An older reader
//! that stands alone gives no answer to a story with one of them; where the two readers agree, this list has no say.
use std::sync::OnceLock;

type Row = Vec<Vec<String>>;
struct Turn { needs: Vec<(bool, Row)>, but: Vec<(bool, Row)>, why: String }

fn turns() -> &'static [Turn] {
    static T: OnceLock<Vec<Turn>> = OnceLock::new();
    T.get_or_init(|| include_str!("turns.txt").lines().filter(|l| !l.is_empty() && !l.starts_with('#')).map(|l| {
        let p: Vec<&str> = l.split('|').map(str::trim).collect();
        let rows = |t: &str| t.split(" ; ").filter(|x| !x.trim().is_empty()).map(|x| {
            let (place, row) = x.trim().split_once(' ').unwrap_or((x, ""));
            (place == "q", row.split(' ').map(|w| w.split('/').map(String::from).collect()).collect())
        }).collect();
        Turn { needs: rows(p[0]), but: rows(p.get(1).unwrap_or(&"")), why: p.get(2).unwrap_or(&"").to_string() }
    }).collect())
}
const NUMBERS: [&str; 19] = ["one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "twenty", "thirty", "forty", "fifty", "hundred", "dozen", "couple"];
/// The words of a sentence: a comma and a percent sign are words of their own, a sign of money is left out
fn words(s: &str) -> Vec<String> {
    let mut t = String::new();
    let c: Vec<char> = s.to_lowercase().chars().collect();
    for (k, x) in c.iter().enumerate() {
        match x {
            '$' | '€' | '£' => {}
            '%' => t.push_str(" %"),
            ',' if c.get(k + 1).is_none_or(|n| n.is_whitespace()) => t.push_str(" ,"),
            '?' | '!' | ';' | ':' | '"' => t.push(' '),
            x => t.push(*x),
        }
    }
    t.split_whitespace().map(|w| w.trim_matches('.').to_string()).filter(|w| !w.is_empty()).collect()
}
fn one(p: &[String], w: &str) -> bool {
    p.iter().any(|a| match a.as_str() { "_" => w != ",", "#" => w.starts_with(|c: char| c.is_ascii_digit()) || NUMBERS.contains(&w), a => a == w })
}
fn fits(p: &[Vec<String>], w: &[String]) -> bool {
    let Some(first) = p.first() else { return true };
    if first.len() == 1 && first[0] == "*" { return (0..=w.len().min(6)).any(|k| fits(&p[1..], &w[k..])) }
    w.first().is_some_and(|x| one(first, x)) && fits(&p[1..], &w[1..])
}
/// What a turn in this story leaves open for a reader without a rule for it, and the sentence in which it stands
pub fn turn(sentences: &[&str]) -> Option<(String, String)> {
    let (asks, told) = sentences.split_last()?;
    let mut all: Vec<(&str, Vec<String>)> = told.iter().map(|s| (*s, words(s))).collect();
    let mut asked = (*asks, words(asks));
    // "A pen costs 2 euros, how much do 3 pens cost" tells and asks in one sentence
    if all.is_empty() {
        let at = (1..asked.1.len().saturating_sub(1)).rev().find(|k| asked.1[*k] == "," && ["how", "what", "when"].contains(&asked.1[k + 1].as_str()))?;
        let rest = asked.1.split_off(at + 1);
        all.push((*asks, std::mem::replace(&mut asked.1, rest)));
    }
    let find = |(q, row): &(bool, Row)| {
        let hit = |w: &[String]| (0..w.len()).any(|k| fits(row, &w[k..]));
        if *q { hit(&asked.1).then_some(asked.0) } else { all.iter().find(|s| hit(&s.1)).map(|s| s.0) }
    };
    // A note of 10 does not pay for 13.60
    let short = |w: &[String]| {
        let n = |x: &String| x.parse::<f64>().ok();
        let note = (0..w.len()).find_map(|k| { let v = n(w.get(k + 2)?)?; (w[k] == "with" && w[k + 1] == "a" && w[k + 3..].iter().take(2).any(|x| matches!(x.as_str(), "note" | "bill" | "coin"))).then_some((k, v)) })?;
        w[..note.0].iter().filter_map(n).any(|p| p > note.1).then_some(())
    };
    if let Some(s) = all.iter().find(|s| short(&s.1).is_some()) { return Some((s.0.trim().to_string(), "What is given is less than the price, so there is no change".into())) }
    turns().iter().find_map(|t| {
        let first = find(t.needs.first()?)?;
        (t.needs.iter().all(|n| find(n).is_some()) && !t.but.iter().any(|n| find(n).is_some())).then(|| (first.trim().to_string(), t.why.clone()))
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_line_says_what_and_why() {
        assert!(turns().len() > 80);
        for t in turns() { assert!(!t.needs.is_empty() && !t.why.is_empty() && t.needs.iter().chain(&t.but).all(|r| !r.1.is_empty() && r.1.iter().flatten().all(|w| !w.is_empty())), "{}", t.why) }
    }
    #[test]
    fn turns_are_heard() {
        let hit = |t: &[&str]| turn(t).is_some();
        assert!(hit(&["Tom and his 3 friends share 24 sweets.", "How many does each child get?"]));
        assert!(hit(&["A mug costs 4 euros.", "Ann buys 5 mugs and gives 2 back.", "How much does she pay?"]));
        assert!(hit(&["A mug costs 4 euros and Ann buys 5 mugs instead of 3, how much does she pay"]));
        for t in [&["A tank is half full.", "20 litres are added.", "How much is in it?"][..], &["A tank loses 1.5 litres an hour.", "How much is in it after a day?"], &["A train goes at 100 km/h.", "How far does it go?"], &["Each of 5 children has 2 friends.", "How many friends are there?"],
            &["A worker earns 2400 euros a month.", "How much does he save in a year?"], &["Mia pays 13.60 euros with a 10 euro note.", "How much change does she get?"], &["A shirt costs 35 euros after it was reduced.", "What was the price before?"]] { assert!(hit(t), "{t:?}") }
        for t in [&["A tank holds 60 litres.", "It is half full.", "20 litres are added.", "How much is in it?"][..], &["A train goes at 100 km/h for 3 hours.", "How far does it go?"], &["A train goes at 100 km/h.", "How far does it go in 2 hours?"], &["A shirt costs 35 euros after it was reduced by 20%.", "What was the price before?"]] { assert!(!hit(t), "{t:?}") }
        assert!(!hit(&["Three friends share 24 sweets.", "How many does each child get?"]));
        assert!(!hit(&["Ann pays 4 euros with a 10 euro note.", "How much does she get back?"]));
    }
}
