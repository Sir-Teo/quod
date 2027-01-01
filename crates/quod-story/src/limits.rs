//! What this reader knows it cannot do. A story that uses one of these turns and comes out open or contradictory is not open for
//! that: it was not understood, and whoever asks is told where. Only turns that people use with one meaning belong here.
use crate::Line;

/// Does this reason say that a sentence can mean two things, and not only that it was not understood? Then no other reader should
/// answer alone. The reasons of this crate begin with "whether" or end in "is open" where people themselves would have to ask.
pub fn doubt(why: &str) -> bool {
    // Whom "they" or "it" names is a question of this grammar, seldom one of the story
    if ["who \"they\" are", "who they are", "what this means"].iter().any(|x| why.starts_with(x)) { return false }
    !why.contains("more than this reader understands") && (why.starts_with("whether ") || why.ends_with(" is open") || why.contains(" really in them") || why.starts_with("what a") && why.contains(" costs was not said"))
}
fn words(s: &str) -> Vec<String> {
    s.to_lowercase().split_whitespace().map(|w| w.trim_matches(|c: char| !c.is_alphanumeric() && c != '$').to_string()).filter(|w| !w.is_empty()).collect()
}
fn number(w: &str) -> bool {
    w.trim_start_matches('$').starts_with(|c: char| c.is_ascii_digit())
}
fn share(w: &str) -> bool {
    w.split_once('/').is_some_and(|(a, b)| [a, b].iter().all(|x| !x.is_empty() && x.bytes().all(|c| c.is_ascii_digit())))
}
/// "Spends 1/4 on shoes", "the first row has only 15": read as a plain number this would be wrong
pub fn never(sentence: &str) -> Option<String> {
    let w = words(sentence);
    let after = |i: usize| w.get(i + 1).map_or("", String::as_str);
    if let Some(i) = (0..w.len()).find(|i| share(&w[*i]) && ["", "on", "to", "for", "in", "and", "at"].contains(&after(*i)) && !(*i > 0 && number(&w[i - 1]))) { return Some(format!("of what {} is a share was not understood", w[i])) }
    if let Some(i) = (1..w.len()).find(|i| ["breaks", "pauses"].contains(&w[*i].as_str()) && number(&w[i - 1])) { return Some(format!("how long the {} {} are was not said", w[i - 1], w[i])) }
    if w.windows(2).any(|x| ["percentage", "percent"].contains(&x[0].as_str()) && ["profit", "loss", "gain", "markup", "margin", "mark-up"].contains(&x[1].as_str())) { return Some("of what the percentage is taken was not understood".into()) }
    let one = w.iter().any(|x| ["first", "last", "second", "third", "other"].contains(&x.as_str()));
    let only = (0..w.len()).any(|i| w[i] == "only" && number(after(i)) && i + 2 == w.len());
    (one && only).then(|| "how one of them differs from the others was not understood".into())
}
/// A question that takes for granted what the story never told: "Leo has 6 marbles. How many did he win?" The 6 is the only number
/// at hand, and it is not the answer.
pub fn untold(told: &[&str], asks: &str) -> Option<String> {
    let (all, asks) = (told.iter().map(|s| words(s)).collect::<Vec<_>>(), words(asks));
    let said = |v: &[&str]| all.iter().flatten().any(|w| v.contains(&w.as_str()));
    let asked = |v: &[&str]| asks.iter().find(|w| v.contains(&w.as_str())).cloned();
    let numbers = all.iter().flatten().filter(|w| number(w)).count();
    let still = !said(&["and", "but"]) && all.iter().all(|w| w.iter().any(|x| ["has", "have", "had", "is", "are", "was", "were"].contains(&x.as_str())));
    if let Some(v) = asked(&["win", "lose", "find", "buy", "get", "receive", "collect", "pick", "add", "sell", "eat", "spend"]).filter(|_| asks.contains(&"did".into()) && still && numbers == 1 && all.len() == 1) { return Some(format!("whether there was anything to \"{v}\" was not said")) }
    if asks.windows(2).any(|w| w[0] == "the" && w[1] == "other") && !said(&["one", "first", "other", "another", "half", "second", "than", "same", "each", "both", "1"]) { return Some("whether the two are alike was not said".into()) }
    // "A hen lays 5 eggs a week. How many do the hens lay?"
    let one_of = |w: &String| w.strip_suffix('s').is_some_and(|x| all.iter().any(|s| s.len() > 1 && s[0] == "a" && s[1] == x) && !all.iter().flatten().any(|y| y == w));
    if let Some(w) = asks.windows(2).find(|w| w[0] == "the" && one_of(&w[1]) && !said(&["another", "other", "two", "both", "second"])) { return Some(format!("whether there is more than one of the {} was not said", w[1])) }
    // "60 people are in the first coach. How many are on the train?"
    let nth = ["first", "second", "third", "last"];
    let place = |w: &[String]| w.windows(4).any(|x| x[0] == "in" && x[1] == "the" && nth.contains(&x[2].as_str()) && ["coach", "carriage", "wagon", "row", "box", "bag", "room", "shelf", "house", "bus", "boat", "class", "table", "field", "basket", "page", "group"].contains(&x[3].as_str()));
    if all.iter().filter(|w| place(w)).count() == 1 && !asks.iter().any(|w| nth.contains(&w.as_str()) || w == "other" || w == "others" || w == "rest") && !said(&["other", "others", "every", "each", "next", "rest", "another"]) && asks.iter().any(|w| ["in", "on", "altogether"].contains(&w.as_str())) { return Some("whether it is the same in the others was not said".into()) }
    let (boys, girls) = (["boys", "boy"], ["girls", "girl"]);
    let children = ["children", "pupils", "students", "kids"];
    if let Some(c) = asked(&children).filter(|_| said(&boys) != said(&girls) && !said(&children) && numbers == 1 && all.len() == 1 && asks.iter().all(|w| w != "least")) { return Some(format!("whether these are all the {c} was not said")) }
    if asks.windows(2).any(|w| w[0] == "more") && asked(&["fit", "fits"]).is_some() && numbers == 1 && !said(&["full", "half", "empty"]) { return Some("whether something is there already was not said".into()) }
    None
}
/// The sentence that is too much, and why
pub fn beyond(lines: &[Line], open: &str) -> Option<(String, String)> {
    let all: Vec<Vec<String>> = lines.iter().map(|l| words(&l.sentence)).collect();
    let has = |w: &[String], p: &str| { let p: Vec<&str> = p.split(' ').collect(); w.windows(p.len()).any(|x| x.iter().zip(&p).all(|(a, b)| a == b)) };
    let find = |f: &dyn Fn(&[String]) -> bool| all.iter().position(|w| f(w));
    let any = |v: &[&str]| find(&|w| v.iter().any(|p| has(w, p)));
    let asks = all.last()?;
    let found = if open.starts_with("that ends in the middle of a day") { Some((all.len() - 1, "whether a day that is used only in part counts")) }
    else if let Some(i) = any(&["further hour", "further day", "further km", "additional hour", "additional day", "every further", "each further", "each additional", "every additional", "for the first"]) { Some((i, "a price that changes after the first one")) }
    else if let Some(i) = any(&["days in a week", "days in a year", "hours in a day", "minutes in an hour", "months in a year"]) { Some((i, "what is always so, told as a part of the story")) }
    else if let Some(i) = any(&["single", "loose"]) { Some((i, "what is not in the boxes together with what is in them")) }
    else if let Some(i) = any(&["shadow", "shadows"]) { Some((i, "how a shadow tells a height")) }
    else if all.iter().flat_map(|w| w.windows(3)).filter(|x| ["pack", "box", "bag"].contains(&x[0].as_str()) && x[1] == "of" && number(&x[2])).map(|x| &x[2]).collect::<std::collections::BTreeSet<_>>().len() > 1 { Some((all.len() - 1, "packs of different sizes side by side")) }
    else if has(asks, "missing") { Some((all.len() - 1, "what is \"missing\"")) }
    // Time for each kilometre, which is no price
    else if has(asks, "pace") { Some((all.len() - 1, "what a pace is")) }
    else if has(asks, "can still be") { Some((all.len() - 1, "what \"can still\" be done")) }
    else if has(asks, "fence") && has(asks, "around") { Some((all.len() - 1, "the way around something")) }
    else if let Some(i) = any(&["lengths", "laps"]) { Some((i, "a length that is swum or run several times")) }
    // "Two sisters have 3.20 and 4.60 euros"
    else if let Some(i) = find(&|w| w.windows(3).any(|x| number(&x[0]) && x[1] == "and" && number(&x[2])) && ["two", "both", "2"].contains(&w[0].as_str())) { Some((i, "who has which of these amounts")) }
    // "9 more boys than girls in a school of 341 pupils"
    else if let Some(i) = find(&|w| has(w, "boys") && has(w, "girls") && has(w, "than") && ["pupils", "children", "students", "members"].iter().any(|v| has(w, v))) { Some((i, "that these two make up all of them")) }
    // "240 rolls before noon and 160 in the afternoon at 0.45 each"
    else if let Some(i) = find(&|w| w.windows(3).any(|x| x[0] == "at" && number(&x[1]) && x[2] == "each") && w.windows(2).any(|x| x[0] == "and" && number(&x[1])) && w.iter().filter(|x| number(x)).count() == 3) { Some((i, "one price for two amounts")) }
    // "Tom needs 20 rolls", and they come in packs of 8
    else if let Some(i) = find(&|w| w.windows(2).any(|x| (x[0] == "needs" || x[0] == "need") && number(&x[1]))).filter(|_| has(asks, "pay") || has(asks, "cost")) { Some((i, "what it costs to buy whole packs for what is needed")) }
    else if open.starts_with("the story does not say enough") && has(asks, "are needed") { Some((all.len() - 1, "how many whole ones that takes")) }
    // "The class collected 184.50 euros and spent 92.80. How much is left?"
    else if let Some(i) = find(&|w| ["collected", "collects", "buys", "bought", "lays"].iter().any(|v| has(w, v))).filter(|_| has(asks, "left") && !has(asks, "money") && open.starts_with("the story does not say this")) { Some((i, "whether there were some before")) }
    // "It sells 3 boxes and 4 eggs"
    else if let Some(i) = find(&|w| ["sells", "sold", "sell"].iter().any(|v| has(w, v)) && w.windows(4).any(|x| number(&x[0]) && ["boxes", "packs", "bags", "crates"].contains(&x[1].as_str()) && x[2] == "and" && number(&x[3]))) { Some((i, "whole boxes and single things in one sale")) }
    else if let Some(i) = find(&|w| w.iter().any(|x| share(x))) { Some((i, "a share of what was there")) }
    else { None };
    found.map(|(i, what)| (lines[i].sentence.clone(), format!("{what} is more than this reader understands")))
}
