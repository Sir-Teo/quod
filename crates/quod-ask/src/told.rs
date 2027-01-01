//! Stories are read twice. The readers of this crate go by numbers with units and by known turns of speech, `quod-story` goes by a
//! grammar, and the two share neither rules nor word lists. So where they come to the same result, this says something about the
//! reading and not only about the arithmetic, and only then does the answer of a story get a grade:
//!
//! | the older readers | `quod-story` | the page |
//! |---|---|---|
//! | an answer | the same | the answer with its grade |
//! | an answer | another one | none; both readings, and which one is meant |
//! | an answer | read, but open, in doubt or contradictory | none, and the reason |
//! | an answer | a sentence that can mean two things ([`quod_story::doubt`]) | none, and the reason |
//! | an answer | a sentence not understood | the answer without a grade, and how it was read; none if the story has a turn for which the older readers have no rule (`turns`) |
//! | none | an answer | the same |
//!
//! `told` is the only place where this is decided. The door gives it the text and the way to all older readers and areas.
use crate::found::Found;
use crate::page::*;
use crate::{numbers, read, roles, tally, turns, Asked};
use quod_area::unit;
use quod_expr::Expr;
use quod_num::Rat;
use quod_story::{Outcome, Reading as Account};

/// Is something told here, and then asked? Two sentences or more with a number, or one that tells something with two numbers
/// before it asks. The part that tells needs a verb: "loan 200000 at 4% for 30 years, how much a month" is a line for a
/// calculator. So is whatever has the signs of a formula.
pub(crate) fn story(t: &str) -> bool {
    if t.len() < 2000 && quod_story::ranked(t) { return true }
    // The power of a unit belongs to a story, any other one to a formula
    let t = &measured(t);
    if t.len() > 2000 || t.contains(['=', '^', '[', ']', '{', '}', '<', '>', '\\', '"', '|', '\n', '≤', '≥']) || !roles::tells(t) { return false }
    if data(t) { return false }
    let low = t.to_lowercase();
    let Some((told, _)) = crate::rates::split(&low) else { return sentences(t).len() > 1 };
    // "work when power is 60 W and time is 10 s" names what it wants and gives the values: a line for a calculator too
    if sentences(t).len() < 2 && told.first().is_some_and(|s| !s.contains(|c: char| c.is_ascii_digit())) { return false }
    // "There are 12 boys in a class of 30, what percentage are girls" tells with two numbers, though only what there is
    if told.iter().any(|s| ["there are ", "there is "].iter().any(|w| s.trim_start().starts_with(w)) && s.split_whitespace().filter(|w| w.starts_with(|c: char| c.is_ascii_digit())).count() > 1) { return true }
    // To be tells nothing by itself, and "30 is what percent of 120" need not wait for the list of verbs
    sentences(t).len() > 1 || told.iter().any(|s| s.split(|c: char| !c.is_alphabetic() && c != '\'').any(|w| !BE.contains(&w) && quod_story::verb(w)))
}
/// "84 m^2" without the sign of a power
fn measured(t: &str) -> String {
    if !t.contains('^') { return t.into() }
    let unit = |w: &str| ["^2", "^3"].iter().any(|p| w.trim_end_matches(['.', ',', '?', ';']).strip_suffix(p).is_some_and(|u| unit::unit(u).zip(unit::unit("m")).is_some_and(|(u, m)| u.dim == m.dim)));
    let w: Vec<&str> = t.split(' ').collect();
    w.iter().enumerate().map(|(k, x)| if k > 0 && number(w[k - 1]).is_some() && unit(x) { x.replace('^', "") } else { x.to_string() }).collect::<Vec<_>>().join(" ")
}
const BE: [&str; 6] = ["", "is", "are", "was", "were", "be"];
/// Points, tables, rows of values and the moves of a game are given, not told
fn data(t: &str) -> bool {
    let w: Vec<&str> = t.split_whitespace().collect();
    let value = |x: &str| { let x = x.trim_matches([',', '.', '?', ';', ':']); !x.is_empty() && x.bytes().all(|c| c.is_ascii_digit() || c == b'.') };
    // "12, 14, missing, 15, 17"
    let row = w.windows(3).any(|x| x.iter().all(|x| value(x) || *x == "missing,"));
    let pair = t.split('(').skip(1).any(|x| x.split_once(')').is_some_and(|(x, _)| x.contains(',') && x.split(',').all(|x| value(x.trim().trim_start_matches('-')))));
    // "1. e4 e5"
    let moves = w.windows(2).any(|x| x[0].strip_suffix('.').is_some_and(|n| !n.is_empty() && n.len() < 4 && n.bytes().all(|c| c.is_ascii_digit())) && (x[1].starts_with("O-O") || x[1].len() < 8 && x[1].contains(|c: char| c.is_ascii_digit()) && x[1].starts_with(|c: char| c.is_ascii_alphabetic())));
    row || pair || moves || t.split_once(':').is_some_and(|(_, x)| x.starts_with(' ') && x.contains(',') && x.contains(';'))
}
/// "4 pens cost 6 euros, how much do 10 pens cost" is two sentences for a grammar. The words stay as they are.
fn heard(text: &str) -> Outcome {
    let o = quod_story::read(text);
    if sentences(text).len() > 1 || !matches!(o, Outcome::NotRead { .. } | Outcome::NotStory) { return o }
    let low = text.to_lowercase();
    let at = ["how", "what", "which"].iter().filter_map(|w| low.match_indices(w).find(|(k, _)| *k > 0 && low.as_bytes()[k - 1] == b' ' && low[k + w.len()..].starts_with(' ')).map(|x| x.0)).min();
    let Some(at) = at.filter(|k| low.len() == text.len() && text.is_char_boundary(*k)) else { return o };
    let (told, asks) = (text[..at].trim().trim_end_matches(','), text[at..].trim_end_matches(['?', ' ', '.']));
    let split = quod_story::read(&format!("{told}. {}{}?", asks[..1].to_uppercase(), &asks[1..]));
    if matches!(split, Outcome::Answer(_)) { split } else { o }
}
/// What the page of a story says, after both kinds of readers were asked. `others` asks all those that have no part in the tally:
/// the areas, and the older readers of this crate. None: this is no story, and nobody but them is to be asked.
pub fn told(text: &str, others: impl FnOnce() -> Asked) -> Option<Asked> {
    // What a question of a known shape asks for is read from its own words. In a story it is one of the two readers
    let mut others = Some(others);
    let mut others = || others.take().map_or_else(|| Asked::done(Page::of(text)), |f| f());
    if !story(text) {
        if let Ok(a) | Err(Some(a)) = crate::asks::asked(text, &mut others) { return Some(a) }
    }
    // A question that is the same as a shorter one is asked as that one, and not read as a story of things
    let mine = if roles::plain(text) || !story(text) && crate::asks::same::known(text) { None } else { counted(text) };
    if !story(text) { return mine.map(Asked::done) }
    // Who knows the shape of the question has a place for each word and each number in it, and needs nobody who confirms the reading, as
    // long as nobody comes to something else
    let shaped = crate::asks::shaped(text);
    let new = stops(heard(text));
    let agreed = matches!((&new, shaped.as_ref().and_then(|p| p.answer.as_ref())), (Outcome::Answer(r), Some(a)) if agree(a, r));
    if let (Some(x), Some(y), false) = (shaped.as_ref().and_then(|p| p.answer.as_ref()), mine.as_ref().and_then(|p| p.answer.as_ref()), agreed) {
        let first = |a: &Answer| amounts(&headline(a)).into_iter().next();
        if !first(x).zip(first(y)).is_some_and(|(a, b)| equal(&a, &b)) {
            let message = format!("This can be read in two ways, and they come to different results: {} is {}, and the count of what is told ends at {}. Say in other words what is wanted.", x.title.to_lowercase(), headline(x), headline(y));
            return Some(Asked::done(Page { problem: Some(Problem { message, word: None, nearest: vec![] }), ..Page::of(text) }));
        }
    }
    let sure = match &new { Outcome::NotRead { why, .. } => !quod_story::doubt(why), Outcome::NotStory => true, Outcome::Open(..) => crate::asks::parted(text), _ => false };
    if sure && shaped.is_some() { return shaped.map(Asked::done) }
    let mut a = shaped.or(mine).map_or_else(others, Asked::done);
    settle(text, &mut a, new);
    Some(a)
}
/// The answer of the tally, if every number of the story has its place in it
fn counted(text: &str) -> Option<Page> {
    let tally::Heard::Tale(t) = tally::read(text) else { return None };
    let v = Expr::rat(t.value.clone());
    let mut f = Found::new("Word problems", t.read).answer(&t.title, vec![t.line.as_str().into()], Grade::EXACT, "Every word and every number of the story has its place in the working, and the units fit");
    if t.line == numbers::plain(&t.value) || t.line == t.value.to_string() { f = f.value(&v) }
    f = f.unit(&t.unit).steps(t.steps.into_iter().map(|(said, how)| match (said.is_empty(), how.is_empty()) { (true, _) => Step::words(how), (_, true) => Step::words(said), _ => Step::new(said, how) }).collect());
    f = t.notes.into_iter().fold(f, |f, n| f.note(n));
    Some(read::page(text, f).0)
}
/// Whoever stops in the middle has not found that the story is open, only that it goes on in a way he cannot follow
fn stops(new: Outcome) -> Outcome {
    match new {
        Outcome::Open(why, before) => match before.lines.iter().find(|l| l.read.is_empty()).map(|l| l.sentence.clone()) { Some(sentence) => Outcome::NotRead { sentence, why, before }, None => Outcome::Open(why, before) },
        o => o,
    }
}
fn settle(text: &str, a: &mut Asked, new: Outcome) {
    let said = a.page.answer.as_ref().filter(|x| !x.lines.is_empty()).map(headline);
    let refuse = |a: &mut Asked, message: String, cards: Vec<Card>| *a = Asked::done(Page { problem: Some(Problem { message, word: None, nearest: vec![] }), cards, ..Page::of(text) });
    match (said, new) {
        (Some(old), Outcome::Answer(r)) => {
            let own = result(&r);
            if a.page.answer.as_ref().is_some_and(|x| agree(x, &r)) { return both(text, &mut a.page, &r) }
            let cards = vec![account(&format!("One reading: {own}"), &r), account_of(&format!("Another reading: {old}"), text, &a.page)];
            refuse(a, format!("Two readers read this story, each in its own way, and they come to different results: {own} or {old}. How each of them read it stands below. Which one is meant? Say it in other words, so that only one is left."), cards)
        }
        (Some(old), Outcome::Two(x, y)) => {
            let cards = vec![account(&format!("One reading: {}", result(&x)), &x), account(&format!("Another reading: {}", result(&y)), &y)];
            refuse(a, two(&x, &y, &old), cards)
        }
        (Some(old), Outcome::Open(why, r) | Outcome::Clash(why, r)) => {
            let cards = vec![account("How each sentence was read", &r), account_of(&format!("How {old} would come out"), text, &a.page)];
            refuse(a, format!("One reader comes to {old} here, but another one finds that the story does not settle it: {why}. So there is no answer. Say it in a sentence more, or in other words."), cards)
        }
        (Some(old), Outcome::NotRead { sentence, why, .. }) if quod_story::doubt(&why) => {
            let cards = vec![account_of(&format!("How {old} would come out"), text, &a.page)];
            refuse(a, format!("One reader comes to {old} here, but another one finds that \"{sentence}\" can be meant in more than one way: {why}. So there is no answer. Say it in a sentence more, or in other words."), cards)
        }
        (Some(old), new @ (Outcome::NotRead { .. } | Outcome::NotStory)) => {
            // Nobody else has read the story to the end, so the reader that is left has to know every turn in it
            // A table of all that follows from a throw is no reading of a story: the turns are about one number
            let one = a.page.answer.as_ref().is_some_and(|x| x.lines.len() == 1);
            if let Some((sentence, why)) = turns::turn(&sentences(text)).filter(|_| one) {
                let cards = vec![account_of(&format!("How {old} would come out"), text, &a.page)];
                return refuse(a, format!("One reader comes to {old} here, but it has no rule for a turn in \"{sentence}\", and no other reader confirms it. What is not sure: {why}. So there is no answer. Say it in other words."), cards);
            }
            alone(text, &mut a.page, if let Outcome::NotRead { sentence, why, .. } = new { Some((sentence, why)) } else { None })
        }
        (None, Outcome::Answer(r)) => { let p = answered(text, &r); *a = Asked::done(p) }
        // A refusal that already names its reason keeps it
        (None, Outcome::Two(x, y)) => { let cards = vec![account(&format!("One reading: {}", result(&x)), &x), account(&format!("Another reading: {}", result(&y)), &y)]; explain(&mut a.page, two(&x, &y, ""), cards) }
        (None, Outcome::Open(why, r) | Outcome::Clash(why, r)) => explain(&mut a.page, format!("The story does not settle this: {why}."), vec![account("How each sentence was read", &r)]),
        (None, Outcome::NotRead { sentence, why, before }) => {
            if a.page.problem.as_ref().is_some_and(|p| vague(&p.message)) { a.page.cards.insert(0, account("How far the story was read", &before)); stopped(&mut a.page, &sentence, &why) }
        }
        (None, Outcome::NotStory) => {}
    }
}
fn two(x: &Account, y: &Account, old: &str) -> String {
    let (x, y) = (result(x), result(y));
    let third = if old.is_empty() || old == x || old == y { String::new() } else { format!(", and another reader comes to {old}") };
    format!("This story can be read in two ways, and they end in different results: {x} or {y}{third}. How each sentence is read in them stands below. Which one is meant? Say it in other words, so that only one is left.")
}
/// Two that share no rules came to it
fn both(text: &str, p: &mut Page, r: &Account) {
    let own = answered(text, r);
    let Some(a) = p.answer.as_mut() else { return };
    // "23" says less than "23 marbles"
    let bare = a.unit.is_none() && a.lines.len() == 1 && a.lines[0].text.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | ',' | '/' | ' '));
    // Miles in hours are no metres in seconds, if nobody spoke of those
    let odd = match (a.unit.clone().or_else(|| a.lines.first().and_then(|l| l.text.split_once(' ')).map(|x| x.1.to_string())), &r.found) {
        (Some(u), Some(f)) => match (of(&u), f.text.iter().flat_map(|t| amounts(t)).next().map(|x| x.unit)) { (Of::Unit(d, x), Some(Of::Unit(e, y))) => d == e && x != y && u.contains('/') && !text.contains(u.as_str()), _ => false },
        _ => false,
    };
    if let (true, Some(x)) = (bare || odd, own.answer) { *a = x }
    if a.lines.len() == 1 && matches!(a.grade.name(), "proved" | "exact" | "unverified" | "none" | "checked") || !a.grade.is_badge() { a.grade = Grade::EXACT }
    a.reason = "Two readers that share no rules read this story, each on its own, and came to the same result".into();
    p.reading = own.reading;
    let working = p.cards.iter().any(|c| matches!(c.body, Body::Steps(_)));
    let cards: Vec<Card> = own.cards.into_iter().filter(|c| c.id != "steps" || !working).collect();
    p.cards.splice(0..0, cards);
    // Nothing that belongs to a grade of the arithmetic alone
    p.cards.retain(|c| c.id != "exactly");
}
pub(crate) const ONE: &str = "Only one of two readers understood this story, so nobody has confirmed how it was read, and the answer has no grade. Check below whether each sentence was read as you mean it";
/// Only an older reader has an answer
fn alone(text: &str, p: &mut Page, stop: Option<(String, String)>) {
    let card = account_of("How each sentence was read", text, p);
    p.cards.insert(0, card);
    if let Some((s, why)) = stop { stopped(p, &s, &why) }
    if let Some(a) = p.answer.as_mut().filter(|a| a.grade.is_badge() || a.grade == Grade::NO_CLAIM) { (a.grade, a.reason) = (Grade::NO_CLAIM, ONE.into()) }
    for c in &mut p.cards { if let Body::Rows(v) = &mut c.body { v.iter_mut().for_each(|r| r.grade = Grade::NO_CLAIM) } }
}
fn stopped(p: &mut Page, sentence: &str, why: &str) {
    let note = if why.is_empty() { format!("The reader that goes by the grammar did not understand \"{sentence}\"") } else { format!("The reader that goes by the grammar stopped at \"{sentence}\": {why}") };
    p.cards.insert(1.min(p.cards.len()), Card::new("stopped", "Not understood by both", Body::Notes(vec![note])));
}
/// Says only that nobody understood it
fn vague(m: &str) -> bool {
    m.starts_with("This story was not understood") || m.starts_with("This was not understood") || m.starts_with("The word \"")
}
fn explain(p: &mut Page, message: String, cards: Vec<Card>) {
    let Some(q) = p.problem.as_mut() else { return };
    if vague(&q.message) { (q.message, q.nearest) = (message, vec![]); p.cards = cards }
}

// ---------- the account of a reading ----------
fn headline(a: &Answer) -> String {
    let t = a.lines.iter().map(|l| l.text.as_str()).collect::<Vec<_>>().join(", ");
    match &a.unit { Some(u) => format!("{t} {u}"), None => t }
}
fn result(r: &Account) -> String {
    r.found.as_ref().map_or(String::new(), |f| f.text.join(" and "))
}
fn table(title: &str, rows: Vec<Vec<String>>) -> Card {
    Card::new("readings", title, Body::Table { head: vec!["Sentence".into(), "Read as".into()], rows })
}
fn account(title: &str, r: &Account) -> Card {
    table(title, r.lines.iter().map(|l| vec![l.sentence.clone(), if l.read.is_empty() { "not read".into() } else { l.read.join("; ") }]).collect())
}
fn sentences(t: &str) -> Vec<&str> {
    let mut v = vec![];
    let mut from = 0;
    for (k, c) in t.char_indices() {
        if matches!(c, '.' | '?' | '!') && t[k + 1..].chars().next().is_none_or(char::is_whitespace) { v.push(t[from..=k].trim()); from = k + 1 }
    }
    v.push(t[from..].trim());
    v.retain(|s| s.split_whitespace().count() > 1);
    v
}
/// An older reader has working and no account of each sentence. Which sentence has a part in the working is what can be told.
fn account_of(title: &str, text: &str, p: &Page) -> Card {
    let bare = |t: &str| t.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
    let steps: Vec<&Step> = p.cards.iter().filter_map(|c| if let Body::Steps(v) = &c.body { Some(v) } else { None }).flatten().collect();
    let own = |s: &str| steps.iter().filter(|x| !bare(&x.say).is_empty() && (bare(s).contains(&bare(&x.say)) || bare(&x.say).contains(&bare(s)))).filter_map(|x| x.math.as_ref().map(|m| m.text.clone())).collect::<Vec<_>>();
    let all = sentences(text);
    let rows: Vec<Vec<String>> = all.iter().enumerate().map(|(k, s)| {
        let v = own(s);
        vec![s.to_string(), if !v.is_empty() { v.join("; ") } else if k + 1 == all.len() { "the question".into() } else { "no line of its own in the working".into() }]
    }).collect();
    let whole = || { let said = &p.reading.conventions; vec![vec![text.trim().to_string(), std::iter::once(&p.reading.text).chain(said).filter(|t| !t.is_empty()).cloned().collect::<Vec<_>>().join(". ")]] };
    table(title, if all.iter().any(|s| !own(s).is_empty()) { rows } else { whole() })
}
/// The page of the new reader alone
fn answered(text: &str, r: &Account) -> Page {
    let asks = r.lines.last().map_or("", |l| l.sentence.as_str());
    let mut f = Found::new("Word problems", asks.trim_end_matches('?'));
    let Some(x) = &r.found else { return Page::of(text) };
    let mut a = Answer { title: "Result".into(), lines: x.text.iter().map(|t| t.as_str().into()).collect(), value: None, decimal: None, unit: None, grade: Grade::NO_CLAIM, reason: ONE.into(), conditions: vec![] };
    // One number with the name of what it counts
    if let [t] = &x.text[..] {
        if let Some((n, v, of)) = t.split_once(' ').and_then(|(n, of)| Some((n, number(n)?, of))).filter(|x| !x.2.contains(|c: char| c.is_ascii_digit())) {
            (a.lines, a.value, a.unit) = (vec![n.into()], Some(Expr::rat(v)), Some(of.into()));
        } else if let Some(v) = number(t).filter(|_| !t.contains(' ')) { a.value = Some(Expr::rat(v)) }
    }
    f.answer = Some(a);
    f.cards.push(account("How each sentence was read", r));
    f = f.steps(x.steps.iter().map(Step::words).collect());
    f = x.assumed.iter().fold(f, |f, n| f.note(format!("Taken for granted: {n}")));
    f = x.loose.iter().fold(f, |f, n| f.note(format!("Read, but not needed: {n}")));
    read::page(text, f).0
}

// ---------- the same result, however it is written ----------
/// An amount as it stands in an answer: how many, the unit if it is one, and by how much it may be rounded
#[derive(Clone, Debug)]
struct Amount { n: Rat, unit: Of, round: Rat }
#[derive(Clone, Debug, PartialEq)]
enum Of {
    /// Bare, or things that are counted
    Number,
    Unit(unit::Dim, Rat),
    /// So many cents, or 100 of them
    Money(Rat),
    Percent,
    /// Minutes after midnight; true if morning or evening is said
    Clock(bool),
}
fn number(t: &str) -> Option<Rat> {
    let t = t.replace(',', "");
    let t = t.strip_prefix('+').unwrap_or(&t);
    match t.split_once('/') {
        Some((a, b)) => Some(Rat::parse(a)? / Rat::parse(b).filter(|b| !b.is_zero())?),
        None => t.starts_with(|c: char| c.is_ascii_digit() || c == '-').then(|| Rat::parse(t))?,
    }
}
fn of(w: &str) -> Of {
    let low = w.to_lowercase();
    let one = |l: &str| l.split(' ').any(|x| x == low);
    if one("% percent") { return Of::Percent }
    if one("cent cents pence penny") { return Of::Money(Rat::frac(1, 100)) }
    if one("$ € £ dollar dollars euro euros pound pounds usd eur gbp") { return Of::Money(Rat::one()) }
    match unit::unit(w).filter(|u| u.coin.is_none() && u.zero.is_zero() && u.pi == 0 && u.root == 1 && u.dim.iter().any(|d| *d != 0)) { Some(u) => Of::Unit(u.dim, u.factor), None => Of::Number }
}
/// All amounts of a line. "2 hours 30 minutes" is one, "7 bags, 2 apples" are two; what stands in brackets is a remark.
fn amounts(line: &str) -> Vec<Amount> {
    let mut t = String::new();
    let mut deep = 0;
    for c in line.replace('−', "-").chars() { match c { '(' => deep += 1, ')' => deep -= 1, _ if deep == 0 => { if matches!(c, '$' | '€' | '£' | '%') { t.push(' ') } t.push(c); if matches!(c, '$' | '€' | '£') { t.push(' ') } } _ => {} } }
    let w: Vec<&str> = t.split_whitespace().map(|x| x.trim_matches([',', ';', '='])).filter(|x| !x.is_empty()).collect();
    let mut v: Vec<Amount> = vec![];
    let mut near = false;
    let mut k = 0;
    while k < w.len() {
        let x = w[k].trim_end_matches('.');
        k += 1;
        if let Some(r) = x.strip_prefix('≈') { near = true; if r.is_empty() { continue } }
        let x = x.trim_start_matches('≈');
        if let Some((h, m)) = x.split_once(':').and_then(|(h, m)| Some((h.parse::<i64>().ok()?, m.get(..2)?.parse::<i64>().ok()?))) {
            let half = w.get(k).map(|x| x.to_lowercase().replace('.', "")).filter(|x| x == "am" || x == "pm");
            let h = match half.as_deref() { Some("pm") if h < 12 => h + 12, Some("am") if h == 12 => 0, _ => h };
            if half.is_some() { k += 1 }
            v.push(Amount { n: Rat::from(60 * h + m), unit: Of::Clock(half.is_some() || h > 12), round: Rat::zero() });
            continue;
        }
        let Some(mut n) = number(x) else { continue };
        if let Some(p) = w.get(k).filter(|p| p.contains('/')).and_then(|p| number(p)) { n = n + p; k += 1 }
        let digits = x.split_once('.').map_or(0, |d| d.1.len());
        let round = if near { Rat::frac(1, 2) / Rat::from(quod_num::Int::from(10).pow(digits as u64)) } else { Rat::zero() };
        near = false;
        // The unit stands behind the number, and "$" before it
        let unit = match w.get(k).map(|u| of(u)) { Some(u) if u != Of::Number => { k += 1; u } _ => match k.checked_sub(2).map(|j| w[j]) { Some(c) if matches!(c, "$" | "€" | "£") => Of::Money(Rat::one()), _ => Of::Number } };
        // 2 hours 30 minutes, and 2 years and 9 months
        if let (Some(b), Of::Unit(d, f)) = (v.last_mut(), &unit) {
            if let Of::Unit(e, g) = &b.unit { if d == e && f < g && &n * f < *g { b.n = &b.n + &(&(&n * f) / g); continue } }
        }
        v.push(Amount { n, unit, round });
    }
    v
}
fn equal(a: &Amount, b: &Amount) -> bool {
    let near = |x: Rat, y: Rat, by: Rat| (&x - &y).abs() <= by;
    let raw = || near(a.n.clone(), b.n.clone(), &a.round + &b.round);
    match (&a.unit, &b.unit) {
        (Of::Unit(d, f), Of::Unit(e, g)) => d == e && near(&a.n * f, &b.n * g, &(&a.round * f) + &(&b.round * g)),
        (Of::Money(f), Of::Money(g)) => near(&a.n * f, &b.n * g, &(&a.round * f) + &(&b.round * g)),
        // Two hours are no two o'clock, and 3:20 is the same in the afternoon if nobody said which
        (Of::Clock(x), Of::Clock(y)) => { let d = &(&a.n - &b.n) / &Rat::from(720); if *x && *y { a.n == b.n } else { d.is_int() } }
        (Of::Clock(_), _) | (_, Of::Clock(_)) => false,
        (Of::Percent, Of::Number) => raw() || near(&a.n / &Rat::from(100), b.n.clone(), b.round.clone()),
        (Of::Number, Of::Percent) => raw() || near(a.n.clone(), &b.n / &Rat::from(100), a.round.clone()),
        (Of::Number, _) | (_, Of::Number) | (Of::Percent, Of::Percent) => raw(),
        _ => false,
    }
}
fn agree(old: &Answer, r: &Account) -> bool {
    let Some(f) = &r.found else { return false };
    let unit = old.unit.as_deref().unwrap_or("");
    let lines: Vec<String> = old.lines.iter().map(|l| if l.text.contains(unit) { l.text.clone() } else { format!("{} {unit}", l.text) }).collect();
    let mut a: Vec<Amount> = lines.iter().flat_map(|l| amounts(l)).collect();
    // The value behind a rounded line
    if let ([x], Some(v)) = (&mut a[..], old.value.as_ref().and_then(Expr::as_rat)) { if equal(x, &Amount { n: v.clone(), unit: x.unit.clone(), round: Rat::zero() }) { (x.n, x.round) = (v, Rat::zero()) } }
    let b: Vec<Amount> = f.text.iter().flat_map(|t| amounts(t)).collect();
    // "2 hours 24 minutes" and "12/5 hours" under each other are one value in two forms
    if old.lines.len() == a.len() && b.len() == 1 && a[1..].iter().all(|x| x.unit != Of::Number && equal(x, &a[0])) { a.truncate(1) }
    if b.is_empty() {
        // "the red rope" and "red rope (3 m)"
        let name = |t: &str| t.to_lowercase().trim_start_matches("the ").trim_start_matches("a ").trim().to_string();
        return f.text.iter().zip(&lines).all(|(x, y)| !name(x).is_empty() && name(y).starts_with(&name(x))) && f.text.len() == lines.len();
    }
    // A share that is said to be less is the same without its sign
    let less = lines.iter().any(|l| l.contains("(a decrease)") || l.contains("less"));
    if less { a.iter_mut().for_each(|x| x.n = x.n.abs()) }
    a.len() == b.len() && a.iter().zip(&b).all(|(x, y)| equal(x, y))
}
#[cfg(test)]
mod tests {
    use super::*;
    fn same(a: &str, b: &str) -> bool {
        let (a, b) = (amounts(a), amounts(b));
        !a.is_empty() && a.len() == b.len() && a.iter().zip(&b).all(|(a, b)| equal(a, b))
    }
    #[test]
    fn results_are_compared_as_amounts() {
        for (a, b) in [("240 cents", "2.40 euros"), ("$60.00", "60 dollars"), ("2 hours 30 minutes", "150 minutes"), ("36", "36 apples"), ("25 %", "25 percent"), ("1/4", "25 percent"), ("3.5 m", "350 cm"), ("≈ 64.3747 minutes", "64 1171/3125 minutes"), ("4:50 pm", "16:50"), ("7 bags, 2 apples left over", "7, 2"), ("1,250 g", "1.25 kg")] { assert!(same(a, b), "{a} and {b}") }
        for (a, b) in [("240 cents", "24 euros"), ("5 hours", "5 minutes"), ("5 hours", "5:00"), ("4:50 pm", "4:50 am"), ("36 apples", "37 apples"), ("3 m", "3 kg"), ("7 bags", "7 bags, 2 apples"), ("≈ 64.3738 minutes", "64.38 minutes"), ("25 percent", "0.5")] { assert!(!same(a, b), "{a} and {b}") }
    }
    #[test]
    fn what_a_story_is() {
        for t in ["Tom has 5 pens. He buys 3 more. How many does he have?", "If a pack holds 6 eggs and I buy 4 packs, how many eggs do I have?", "A shirt costs 20 euros. It is 10% off. What do I pay?", "A garden is 5 m longer than wide and has an area of 84 m^2. How long is the fence around it?"] { assert!(story(t), "{t}") }
        for w in BE { assert!(!quod_story::verb(w), "{w}") }
        for t in ["15% of 80", "loan 200000 at 4% for 30 years", "3 kg in pounds", "what is 15% of 80?", "loan 200000 at 4% for 30 years, what is the monthly payment", "f(x) = x^2. What is f(3)?", "how many days until christmas", "What is 12 times 12?", "what opening is 1. e4 c5", "fen after 1. e4 e5 2. Nf3 Nc6 3. Bc4 Bc5 4. O-O", "corners of my land are (0,0), (100,0), (100,50). how big is it", "our sales were 5, 7, 6, 9, 11. what comes next", "work when power is 60 W and time is 10 s", "table size,price: 50,200; 70,260; 100,330. what would 85 cost", "population of France in 1990", "triangle with sides 3, 4 and 5, what is the area", "30 is what percent of 120"] { assert!(!story(t), "{t}") }
    }
}
