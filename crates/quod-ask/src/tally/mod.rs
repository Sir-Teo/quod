//! Stories in a few sentences as a tally: what there is, what one of each costs or holds, how it changes, and what is asked for.
//!
//! No reader here belongs to one kind of story. [`lex`] finds the numbers with their units, [`parse`] what each of them counts and
//! which verb it stands with, and [`solve`] has a few ways of working, a product, a sum of changes, the way to a goal. A way counts
//! only if every number has a say in its answer ([`heeded`]) and it ends in the unit that was asked for. If two of them end in
//! different numbers, none is right.
mod account;
mod common;
mod lex;
mod parse;
mod settle;
mod solve;
mod special;
mod whom;
use quod_num::Rat;
use solve::{num, Out, Show};

pub struct Tale {
    pub title: String,
    pub value: Rat,
    pub line: String,
    pub unit: String,
    pub steps: Vec<(String, String)>,
    pub notes: Vec<String>,
    pub read: String,
}
const COLOURS: &str = "red blue green yellow white black brown pink orange purple golden silver big small large old new";
/// Nobody has half of one of these
const WHOLE: &str = "person child man woman boy girl pupil student guest passenger adult car ticket visitor animal marble sticker card coin stamp book ball balloon toy doll dog cat horse cow sheep pig goat hen chicken duck rabbit bird fish";
/// Stories with a law of nature, or of chance, behind them. Others read these.
const DEEP: &str = "shadow shadows thrown throw dropped halflife gravity pendulum accelerates accelerate acceleration decelerates brakes resistor resistors resistance voltage volts volt amps ampere parallel probability odds dice coin deck compound compounded depreciates lever density pressure kwh watts watt power energy tax bracket mortgage loan apr scale map triangle circle radius diameter circumference carbon isotope radioactive decays decay doubling permutations combinations arrange arranged random randomly ways graph vertices edges faces molar naoh hcl colours colors inflation";
/// Turns of speech that say nothing more, or the same as fewer words do
fn spoken(t: &str) -> String {
    let mut t = format!(" {} ", t.trim());
    for (a, b) in [
        (" and the same way back", " and back"), (" and the way back", " and back"), (" km home", " km back"), (" and back home", " and back"), (" and home again", " and back"), (" every day from monday to friday", " 5 days a week"), (" from monday to friday", " 5 days a week"),
        (" if it sells all of them", ""), (" if he sells all of them", ""), (" if she sells all of them", ""), (" if they are all sold", ""), (" if all of them are sold", ""), (" and do not come", ""), (" and don't come", ""), (" and cannot come", ""), (" and can't come", ""),
        (" per m2", " per square metre"), (" per m²", " per square metre"), (" per m3", " per cubic metre"), (" per m³", " per cubic metre"),
        (" ice cream", " ice-cream"), (" right away", ""), (" per week?", " a week?"), (" an hour of parking", " parking for one hour"), (" is on page 1", " has read pages 1"), (" is on page ", " has read pages "), (" about ", " \u{1}"), (" approximately ", " \u{1}"), (" roughly ", " \u{1}"), (" that is \u{1}", " that is "),
    ] {
        while let Some(k) = t.to_lowercase().find(a).filter(|k| t.is_char_boundary(*k) && t.is_char_boundary(k + a.len())) { t.replace_range(k..k + a.len(), b) }
    }
    // "A third of what Paul has" is a third as much as Paul. What it is a part of has to have a name
    let w: Vec<&str> = t.split(' ').collect();
    // "I spent 45, which is 30 % of what I had": that is said of the 45, and nothing goes off them
    let own = |k: usize| w[k + 2] == "I" && w[k.saturating_sub(4)..k].contains(&"is");
    if let Some(k) = w.windows(4).position(|w| w[0] == "of" && w[1] == "what" && w[2].starts_with(char::is_uppercase) && lex::is(w[3].trim_end_matches(['.', ',', '?']), "has had gets got earns pays paid")).filter(|k| !own(*k)) {
        let end = &w[k + 3][w[k + 3].trim_end_matches(['.', ',', '?']).len()..];
        t = [&w[..k], &["as", "much", "as", &format!("{}{end}", w[k + 2])], &w[k + 4..]].concat().join(" ");
    }
    // "A class of 27 wears glasses": those are pupils
    if let Some(k) = t.to_lowercase().find(" class of ").filter(|k| t.is_char_boundary(k + 10)) {
        let mut w = t[k + 10..].splitn(3, ' ');
        if let (Some(n), Some(v)) = (w.next(), w.next()) { if n.bytes().all(|b| b.is_ascii_digit()) && !n.is_empty() && parse::verb(v).is_some() { t.insert_str(k + 10 + n.len(), " pupils") } }
    }
    // The pupils of a class are the children who pay
    let low = t.to_lowercase();
    if let Some(p) = ["pupil", "student"].iter().find(|p| low.contains(&format!(" {p}"))) {
        for (a, many) in [(" children", true), (" child", false), (" kids", true), (" kid", false)] {
            while let Some(k) = t.to_lowercase().find(a).filter(|k| t.is_char_boundary(*k) && t.is_char_boundary(k + a.len()) && !t[k + a.len()..].starts_with(char::is_alphabetic)) { t.replace_range(k..k + a.len(), &format!(" {p}{}", if many { "s" } else { "" })) }
        }
    }
    // "A litre of milk costs 1.15": the price is for one
    for (a, b) in [("a litre of ", "1 litre of "), ("a liter of ", "1 liter of "), ("a kilo of ", "1 kilo of "), ("a metre of ", "1 metre of "), ("a kilometre of ", "1 kilometre of "), ("a pound of ", "1 pound of ")] {
        if let Some(r) = t.to_lowercase().strip_prefix(&format!(" {a}")) { if r.split(' ').nth(1).is_some_and(|w| w == "costs") { t.replace_range(1..1 + a.len(), b) } }
    }
    // "A ten-pound note": the number and the coin are two words
    let w: Vec<String> = t.split(' ').map(String::from).collect();
    t = w.iter().enumerate().map(|(k, x)| match x.split_once('-') {
        Some((n, c)) if lex::is(c, "pound euro dollar cent pence penny franc") && w.get(k + 1).is_some_and(|x| lex::is(x.trim_end_matches(['.', ',', '?']), "note notes bill bills banknote banknotes coin coins")) => format!("{n} {c}"),
        _ => x.clone(),
    }).collect::<Vec<_>>().join(" ");
    // "15 stickers more than Lucas", "every day but Sunday", and years that only say which of the two was first
    let w: Vec<&str> = t.split(' ').collect();
    let digits = |x: &str| !x.is_empty() && x.bytes().all(|b| b.is_ascii_digit());
    if let Some(k) = (1..w.len().saturating_sub(3)).find(|k| digits(w[*k]) && matches!(w[k + 2], "more" | "fewer" | "less") && w[k + 3] == "than" && w[k + 1].ends_with('s') && lex::measure(&[w[k + 1]], false).is_none()) {
        let mut w = w.clone();
        w.swap(k + 1, k + 2);
        t = w.join(" ");
    }
    for a in [" except ", " but ", " apart from ", " except for ", " except on "] {
        for d in ["monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday"] {
            let a = format!(" every day{a}{d}");
            if let Some(k) = t.to_lowercase().find(&a).filter(|k| t.is_char_boundary(*k) && t.is_char_boundary(k + a.len())) { t.replace_range(k..k + a.len(), " 6 days a week") }
        }
    }
    let w: Vec<&str> = t.split(' ').collect();
    let years: Vec<usize> = (1..w.len()).filter(|k| w[k - 1].eq_ignore_ascii_case("in") && w[*k].len() == 4 && digits(w[*k]) && (w[*k].starts_with("19") || w[*k].starts_with("20"))).collect();
    if let [a, b] = years[..] { if t.to_lowercase().contains("by what percent") && w[a] < w[b] { t = w.iter().enumerate().filter(|(k, _)| ![a, a - 1, b, b - 1].contains(k)).map(|x| *x.1).collect::<Vec<_>>().join(" ") } }
    // "About 80 cm" is 80 cm, and "about cats" is not
    let mut out = String::new();
    let parts: Vec<&str> = t.split('\u{1}').collect();
    for (k, p) in parts.iter().enumerate() {
        if k > 0 && !p.starts_with(|c: char| c.is_ascii_digit()) { out.push_str("about ") }
        out.push_str(p);
    }
    if out.to_lowercase().contains("with vat") { for x in [" without 19% vat", " without 20% vat"] { if let Some(k) = out.to_lowercase().find(x) { out.replace_range(k..k + 8, " plus") } } }
    out
}
type Way = fn(&parse::Story) -> Option<Out>;
fn ways() -> Vec<(&'static str, Way)> {
    let mut v: Vec<(&'static str, Way)> = vec![("chain", solve::chain), ("goal", solve::goal), ("state", solve::state), ("needed", whom::needed), ("spared", whom::spared)];
    v.extend(special::WAYS.iter().chain(common::WAYS).copied());
    v
}
/// A story that was worked out, before anybody asked whether all of its words were heard
struct Worked {
    tale: Tale,
    /// The same story read in another way, which ends in another number
    other: Option<Tale>,
    words: Vec<lex::Token>,
    story: parse::Story,
    out: Out,
    ways: Vec<&'static str>,
}
/// What is to be said of a story
pub enum Heard {
    Tale(Box<Tale>),
    /// Its numbers fit together, but a word was passed over or it can be read in two ways. What to say of it
    Refused(String),
    Nothing,
}
pub fn read(t: &str) -> Heard {
    let Some(a) = tell(t) else { return Heard::Nothing };
    let said = |x: &Tale| format!("{} {}", x.line, x.unit).trim_end().to_string();
    if let Some(b) = &a.other {
        let how = |x: &Tale| x.steps.last().map_or(said(x), |s| if s.1.is_empty() { said(x) } else { format!("{} ({})", said(x), s.1) });
        return Heard::Refused(format!("This story can be read in two ways, and they end in different numbers: {} or {}. Say it in other words, so that only one of them is left.", how(&a.tale), how(b)));
    }
    let heard = account::account(&account::told(&a, &again(&a)));
    match heard {
        Ok(_) => Heard::Tale(Box::new(a.tale)),
        Err(k) => {
            let w = k.iter().map(|k| a.words[*k].raw.clone()).fold(vec![], |mut v: Vec<String>, w| { if !v.contains(&w) { v.push(w) } v });
            Heard::Refused(account::unheard(&w))
        }
    }
}
/// Does this word stand where the name of a person or a thing does?
pub fn by_place(w: &[&str], k: usize) -> bool { account::by_place(w, k) }
/// The verbs of a story that nobody knows
pub fn strange(t: &str) -> Vec<String> { lex::lex(&spoken(t)).map_or(vec![], |w| account::strange(&w)) }
/// The answer to the same story with another word in the place of one, or without it
fn again(a: &Worked) -> impl Fn(usize, &str) -> Option<(quod_num::Rat, String)> + '_ {
    |k, other| tell(&a.words.iter().enumerate().filter_map(|(j, x)| if j == k { (!other.is_empty()).then_some(other) } else { Some(x.raw.as_str()) }).collect::<Vec<_>>().join(" ")).map(|x| (x.tale.value, x.tale.unit))
}
fn tell(t: &str) -> Option<Worked> {
    if t.len() > 700 || t.split_whitespace().count() < 7 || t.contains(['=', '[', '{', '^', '\\', ';']) { return None }
    let low = t.to_lowercase();
    // The train is longer than the signal, but not than the bridge
    if low.contains("train") && (low.contains("bridge") || low.contains("tunnel")) && low.contains(" long") { return None }
    // "At the age of 6 Karl was 1.15 m tall": an age counts nothing, and nobody grows at one rate for life
    if [" age of ", " at age ", " aged "].iter().any(|a| format!(" {low}").split(a).skip(1).any(|r| r.starts_with(|c: char| c.is_ascii_digit()))) && !["how old", "what age", "average age", "what is the age"].iter().any(|a| low.contains(a)) { return None }
    // A loan without interest is only shared out
    let plain = low.contains("instalment") && !low.contains(['%']) && !low.contains("interest") && !low.contains("percent");
    if DEEP.split(' ').filter(|w| !(plain && *w == "loan")).any(|w| low.split(|c: char| !c.is_alphanumeric()).any(|x| x == w)) || low.contains(" a die") || low.contains("through a ") || low.contains("half life") || low.contains("half-life") { return None }
    // "How long would a faster car need": how much faster is not said
    if low.rsplit(['.', ',']).next().is_some_and(|q| { let w: Vec<&str> = q.split_whitespace().collect(); w.windows(3).any(|x| matches!(x[0], "a" | "an" | "another") && x[1].ends_with("er") && lex::is(x[1], "faster slower bigger smaller larger heavier lighter longer shorter older younger cheaper stronger weaker taller better deeper wider") && x[2].chars().all(char::is_alphabetic)) }) { return None }
    // "Twice as much as both together": of what these have together, and not of the last one
    let all: Vec<&str> = low.split_whitespace().map(|w| w.trim_matches([',', '.', '?', '!'])).collect();
    if all.windows(3).any(|w| lex::is(w[0], "as than") && (w[1] == "both" || w[1] == "all" || w[1] == "the") && lex::is(w[2], "together of others two three")) { return None }
    // Which teams are possible is a matter of choosing, and not of how many play at the same time
    if ["teams are possible", "groups are possible", "committees are possible", "pairs are possible"].iter().any(|w| low.contains(w)) { return None }
    let plain: Vec<&str> = low.split_whitespace().map(|w| w.trim_matches([',', '.', '?', '!'])).collect();
    let number = |w: &str| w.starts_with(|c: char| c.is_ascii_digit());
    // "How many teams of 5 can be formed from 12 players"
    if plain.windows(5).any(|w| lex::is(w[0], "teams groups committees pairs crews") && w[1] == "of" && number(w[2]) && lex::is(w[3], "can could") && w[4] == "be") { return None }
    // The salt of a solution is weighed and the water measured, so a share of its litres is no answer
    if low.contains('%') && plain.iter().any(|w| lex::is(w, "solution saline brine")) && plain.iter().any(|w| lex::is(w, "salt sugar nacl powder")) && ["how much salt", "how much sugar", "how much nacl", "how much powder"].iter().any(|w| low.contains(w)) && plain.iter().any(|w| lex::is(w, "l ml litre litres liter liters")) { return None }
    // A cake of 30 cm is more than one and a half times a cake of 20 cm
    let sized: Vec<(&str, String)> = plain.windows(3).filter(|w| number(w[0]) && lex::is(w[1], "cm mm m inch inches metre meter centimetre centimeter") && w[2].chars().all(char::is_alphabetic) && !lex::is(w[2], "tall high long wide deep thick away apart off and or of on per a each every")).map(|w| (w[0], lex::singular(w[2]))).collect();
    if sized.iter().any(|a| sized.iter().any(|b| a.1 == b.1 && a.0 != b.0) && !lex::is(&a.1, crate::rates::LONG)) { return None }
    // The sisters of one brother are the sisters of the others as well
    const KIN: &str = "brother brothers sister sisters sibling siblings cousin cousins";
    if plain.windows(5).any(|w| lex::is(w[0], "each every") && lex::is(w[1], "brother sister child sibling cousin boy girl kid") && lex::is(w[2], "has have got") && lex::is(w[4], KIN)) || plain.windows(5).any(|w| w[0] == "of" && lex::is(w[2], KIN) && lex::is(w[3], "has have") ) && lex::is(plain[0], "each every") { return None }
    // "A brick weighs 1 kg plus half a brick": what is asked for is in its own weight
    if plain.windows(4).enumerate().any(|(k, w)| lex::is(w[0], "plus and") && lex::is(w[1], "half quarter third") && lex::is(w[2], "a an its the of") && plain[..k].contains(&w[3]) && plain[..k].iter().any(|v| lex::is(v, "weighs costs weigh cost is"))) { return None }
    let words = lex::lex(&spoken(t))?;
    let mut s = parse::story(&words)?;
    // "Milk costs 1.20 a litre and rises by 10 cents": every litre costs more, and not all of them together
    const MOVES: &str = "rise fall drop increase decrease grow climb sink reduce raise lower cut";
    if s.facts.iter().any(|f| f.rate() && f.u.contains_key("$")) && s.facts.iter().any(|f| f.is_amount() && f.u == lex::one("$") && f.per.is_none() && (lex::is(f.verb, MOVES) || f.verb == "get" && f.has("raise rise increase"))) && s.facts.iter().filter(|f| f.rate() && f.u.contains_key("$") && !f.u.keys().any(|n| lex::is(n, "s day week month year night")) || f.has("room") && f.rate()).count() != 1 { return None }
    // "He charges 40 euros and 50 an hour": the fifty are euros as well
    let coins: Vec<usize> = s.facts.iter().filter(|f| f.u == lex::one("$")).map(|f| f.line).collect();
    let hourly = lex::Units::from([("s".to_string(), -1)]);
    for f in s.facts.iter_mut().filter(|f| f.u == hourly && coins.contains(&f.line)) { f.u.insert("$".into(), 1); }
    // One number alone gives no other one, and nothing is divided by zero
    let count = words.iter().filter(|w| !matches!(w.t, lex::Tok::Word(_) | lex::Tok::Comma | lex::Tok::Stop)).count();
    let known: usize = s.facts.iter().filter(|f| !(f.asks && f.kind == parse::Kind::Amount && f.v.is_one() && f.link.is_none())).map(|f| 1 + f.link.is_some() as usize + matches!(f.kind, parse::Kind::Shape(_)) as usize).sum();
    if s.facts.is_empty() || count.max(known) < 2 && !(s.facts[0].kind == parse::Kind::Share && s.facts[0].per.is_some() && s.ask.has("full")) && !s.facts.iter().any(|f| f.has("all") && f.has("but")) || s.facts.iter().any(|f| f.v.is_zero() && f.u != lex::one("deg") && f.kind != parse::Kind::Clock) { return None }
    // "12 pirates share 60 coins. Then the captain takes 5": from whom, nobody says, and what he takes is not what each pirate has.
    // Only what the one takes or gives who is asked about changes his share
    if let Some(at) = s.facts.iter().filter(|f| { const SHARE: &str = "share shares shared split splits divide divides divided"; f.has(SHARE) || lex::is(f.verb, SHARE) || f.said.split(' ').any(|w| lex::is(&w.to_lowercase(), SHARE)) }).map(|f| f.line).min() {
        let asked = |f: &parse::Fact| f.said.split(|c: char| !c.is_alphanumeric()).any(|w| { let w = w.to_lowercase(); lex::is(&w, "he she they") || !parse::small(&w) && parse::verb(&w).is_none() && w.chars().all(char::is_alphabetic) && measureless(&w, &s) && s.ask.words.iter().any(|x| lex::singular(&x.to_lowercase()) == lex::singular(&w)) });
        if s.facts.iter().any(|f| f.line > at && f.is_amount() && !f.asks && (f.u.is_empty() || s.facts.iter().any(|g| g.line <= at && g.u == f.u)) && !asked(f)) { return None }
    }
    // How long it rained belongs to no other time, and hours are no part of a cake
    if s.facts.iter().any(|f| lex::is(f.verb, "rain snow") && f.u == lex::one("s")) && !s.ask.has("rain rained snow snowed water") { return None }
    if s.facts.iter().any(|f| f.kind == parse::Kind::Share) && s.facts.iter().all(|f| f.kind == parse::Kind::Share || f.u == lex::one("s") && f.is_amount()) && s.ask.has("much left") { return None }
    // What is left is a difference, and no product alone
    let left = s.ask.has("left remain remains remaining");
    // What is not is known to one way of working only
    let mut found: Vec<(&'static str, Out)> = if s.ask.not { vec![("state", solve::state as Way)] } else { ways() }.into_iter().filter(|w| w.0 != "chain" || !left).filter_map(|(n, w)| w(&s).map(|o| (n, o)).filter(|(_, o)| (n != "state" || !echo(o, &s)) && (matches!(n, "legs of a way" | "legs" | "trade" | "snail" | "strikes" | "relations" | "packs" | "bought" | "deed" | "third piece" | "break even") || heeded(w, &s, o)))).collect();
    // "How much heavier is the dog" asks for the difference, and not for the dog
    const MORE: &str = "heavier lighter older younger taller shorter longer higher lower deeper wider thicker thinner bigger smaller larger warmer colder hotter cooler cheaper dearer faster slower";
    if s.ask.said.to_lowercase().split("how much ").skip(1).any(|r| r.split(|c: char| !c.is_alphabetic()).next().is_some_and(|w| lex::is(w, MORE))) { found.retain(|x| ["difference", "more", "less"].iter().any(|w| x.1.title.to_lowercase().contains(w))) }
    if found.iter().any(|x| x.0 == "times more") { found.retain(|x| x.0 == "times more") }
    // What has arrived is a part of what was ordered, and does not come on top of it
    if found.iter().any(|x| x.0 == "to come") { found.retain(|x| x.0 == "to come") }
    let ways: Vec<&'static str> = found.iter().map(|x| x.0).collect();
    let mut o = found.pop()?.1;
    let other = found.iter().find(|(_, x)| x.v != o.v || x.u != o.u).map(|x| x.1.clone());
    // How long it takes, falls or burns is a time, and not the way that is made in it. How long it is, or has to be, is a length
    let said = s.ask.said.to_lowercase();
    let does = ["how long do ", "how long does ", "how long did ", "how long will ", "how long would ", "how long can ", "how long could ", "how long must ", "how long should "].iter().any(|t| said.contains(t));
    if said.contains("how long ") && (s.ask.has("take takes need needs") || does && !s.ask.has("be become becomes get gets grow grows")) && ![lex::one("s"), lex::one("month")].contains(&o.u) { return None }
    // Two ropes burn at the same time or one after the other, and two buses need no longer than one
    let time = lex::one("s");
    let longer = o.u == time && does && s.facts.iter().filter(|f| f.u == time && !f.asks).all(|f| f.v < o.v);
    let row = ["after the other", "after another", "in a row", "one by one", "after each other", "one at a time"].iter().any(|t| low.contains(t));
    let many = plain.windows(3).any(|w| w[0] == "long" && lex::is(w[1], "do did will would can could must should") && w[2] != "they" && w[2] != "we" && w[2] != "i" && w[2] != "you");
    if longer && many && !row && (s.ask.has("burn bake dry boil cook grow sleep fly travel melt freeze") || s.ask.has("take need") && s.ask.has("bus buses train trains car cars plane planes ship ships man men woman women boy boys girl girls child children person people runner runners friend friends dog dogs cat cats worker workers painter painters")) { return None }
    if let Some((_, x)) = found.into_iter().next().filter(|_| other.is_none()) { o = x }
    // The side of a square is no perimeter
    if s.ask.has("side sides edge edges wide width length radius diameter") && !s.ask.has("perimeter area volume") && ["perimeter", "circumference"].iter().any(|w| low.contains(w)) && o.title.is_empty() { return None }
    // "Oranges cost 3 for 2 euros. How many do I get for 10 euros" asks for oranges and not for money
    let counted = said.split_once("how many ").and_then(|x| x.1.split_whitespace().next());
    if o.u == lex::one("$") && counted.is_some_and(|w| !lex::is(w, "euro euros dollar dollars cent cents pound pounds pence francs yen rupees")) { return None }
    // What is in a pool some hours after somebody began to empty it is the rest, and not what has run out
    if [" is in ", " are in ", " left", " still"].iter().any(|t| said.contains(t)) && (o.title.is_empty() || o.title == "Result") && s.facts.iter().any(|f| lex::is(f.verb, "empty drain leak evaporate") || f.has("empties empty drains drained emptied")) { return None }
    // "How many more girls than boys" asks for the difference, and not for the girls
    if ["how many more ", "how many fewer ", "how much more ", "how much less "].iter().any(|w| said.contains(w)) && said.contains(" than ") && !["difference", "more", "less"].iter().any(|w| o.title.to_lowercase().contains(w)) { return None }
    // What each person pays is not what all of them pay
    if o.title == "Altogether" && s.ask.words.windows(2).any(|w| lex::is(&w[0], "each every") && lex::is(&w[1], "person child man woman boy girl pupil student guest visitor friend passenger adult member family")) { return None }
    let show = Show(&s);
    // "After how many weeks can he buy it": when a week is over
    let whole = s.ask.says("after how many") || s.ask.says("how many") && s.ask.has("can until");
    // Whoever saves 15 a week has the money at the end of a week
    let saved = || s.facts.iter().filter(|f| f.verb == "save" && s.ask.unit.is_none()).find_map(|f| f.per.as_ref());
    // The money of a week or a month comes at its end
    let whole = whole || s.ask.says("how many") && o.title.is_empty() && s.ask.unit.as_ref().is_some_and(|x| s.facts.iter().any(|f| f.rate() && f.u.contains_key("$") && lex::is(f.verb, "save earn get") && f.per.as_ref().is_some_and(|p| p.u == x.u && p.size == x.size && (p.u != lex::one("s") || p.size >= Rat::from(86400)))));
    if let Some(x) = s.ask.unit.as_ref().filter(|_| whole).or_else(saved).filter(|x| x.u == o.u) {
        let v = &o.v / &x.size;
        if !v.is_int() && s.facts.iter().any(|f| f.per.as_ref().is_some_and(|p| p.size == x.size && p.u == x.u)) {
            let up = &Rat::from(v.floor()) + &Rat::one();
            o.notes.push(format!("It would be {} exactly, and so it is enough after {}.", num(&v), num(&up)));
            o.v = &up * &x.size;
        }
    }
    // Paint and milk are bought in whole cans and bottles, and only fuel runs out of a pump
    if let Some(x) = s.ask.unit.as_ref().filter(|x| x.u == lex::one("l") && x.u == o.u && s.ask.has("buy") && !pumped(&low)) {
        let v = &o.v / &x.size;
        if !v.is_int() {
            let up = &Rat::from(v.floor()) + &Rat::one();
            o.notes.push(format!("About {} {} would be needed, and only whole ones are sold.", crate::numbers::plain(&crate::numbers::round_to(&v, 2)), x.name));
            o.v = &up * &x.size;
        }
    }
    // People and boxes come in whole numbers
    if let (Some(n), false) = (solve::thing(&o.u).filter(|n| *n != "%"), o.v.is_int()) {
        let fits = s.ask.has("can could possible formed form filled full complete whole fit fits") || s.ask.has("over from") || ["piece", "strip", "slice", "length"].contains(&n) && !low.contains(" need") || s.ask.says("out of") || s.ask.says("do i get") || s.ask.says("do you get") || s.ask.says("do we get");
        let whole = Rat::from(o.v.floor());
        if let ([a, b], true) = (&s.facts[..], o.round != 0 && fits && s.ask.has("left remain remains over")) {
            if a.is_amount() && b.rate() && b.u.get(n) == Some(&-1) { o.notes.push(format!("{} are left over.", show.text(&(&a.v - &(&whole * &b.v)), &a.u))) }
        }
        if let Some((x, _)) = s.facts[0].link.as_ref().filter(|l| l.1 == o.u && o.round != 0 && s.ask.has("over remain remains")) { o.notes.push(format!("{} are left over.", show.text(&(x - &(&whole * &s.facts[0].v)), &o.u))) }
        if o.round != 0 && fits { o.notes.push(format!("{} fit exactly, so {} whole ones.", num(&o.v), num(&whole))); o.v = whole }
        else if o.round != 0 { o.notes.push(format!("It would be {} exactly, so {} are needed.", num(&o.v), num(&(&whole + &Rat::one())))); o.v = &whole + &Rat::one() }
        else if lex::is(n, WHOLE) { return None }
    }
    // What a car is worth is no number of cars
    if s.ask.has("worth value") && solve::thing(&o.u).is_some_and(|n| n != "$" && n != "%") { o.u = lex::Units::new() }
    // Three parrots share something, and nobody counted their legs
    if s.ask.noun.as_deref().is_some_and(|n| lex::is(n, "leg foot wheel tyre tire eye ear wing") && !o.u.contains_key(n) && !s.facts.iter().any(|f| f.u.contains_key(n))) { return None }
    // Twice as many books as pens are books
    if let (Some(a), Some(b)) = (s.ask.u.as_ref().and_then(solve::thing), solve::thing(&o.u)) { if a != b && ![a, b].contains(&"$") && ![a, b].contains(&"%") { o.u = lex::one(a) } }
    o.notes.extend(s.notes.iter().cloned());
    o.notes.dedup();
    let (tale, other) = (finish(o.clone(), &show, &s), other.map(|x| finish(x, &show, &s)));
    Some(Worked { tale, other, words, story: s, out: o, ways })
}
/// Is this about what comes out of a pump?
fn pumped(t: &str) -> bool { t.split(|c: char| !c.is_alphabetic()).any(|w| lex::is(w, "fuel petrol gas gasoline diesel kerosene drive drives driving car miles km")) }
/// No name of the things that are counted here
fn measureless(w: &str, s: &parse::Story) -> bool { !s.facts.iter().any(|f| f.u.contains_key(&lex::singular(w))) }
/// Every number of the story has a say in the answer: with another number in its place another answer would come out. An
/// answer that stays the same has passed over something that was told.
fn heeded(way: Way, s: &parse::Story, o: &Out) -> bool {
    let other = |t: &parse::Story| way(t).is_none_or(|x| x.v != o.v || x.u != o.u);
    let more = &Rat::from(1009) / &Rat::from(997);
    (0..s.facts.len()).all(|k| {
        let f = &s.facts[k];
        // One of something may be the article before it, and all of it is all
        // "All but 9" says what is left, and of red and blue ones only the blue ones may be asked for
        let aside = f.has("but") || f.is_amount() && s.ask.label.iter().any(|l| lex::is(l, COLOURS) && !f.label.contains(l) && s.facts.iter().any(|g| g.u == f.u && g.label.contains(l))) && f.label.iter().any(|l| lex::is(l, COLOURS));
        let one = aside || f.v.is_one() && f.kind != parse::Kind::Clock || matches!(f.kind, parse::Kind::Shape(_));
        let change = |to: &dyn Fn(&mut parse::Fact)| { let mut t = s.clone(); to(&mut t.facts[k]); other(&t) };
        (one || change(&|f| f.v = if f.kind == parse::Kind::Clock { &f.v + &Rat::from(7) } else { &f.v * &more })) && (aside || f.link.as_ref().is_none_or(|l| l.0.is_one()) || change(&|f| if let Some(l) = &mut f.link { l.0 = &l.0 * &more }))
    })
}
/// A number that the story itself gives is no answer, but for what somebody was given and what was left out
fn echo(o: &Out, s: &parse::Story) -> bool {
    s.facts.len() > 1 && s.facts.iter().any(|f| f.kind == parse::Kind::Amount && f.v == o.v && f.u == o.u && f.link.is_none() && !(f.sign < 0 && f.has("to")))
        && !o.steps.iter().rev().take(1).any(|x| x.1.contains(" = "))
}
fn finish(mut o: Out, show: &Show, s: &parse::Story) -> Tale {
    if o.u == lex::one("clock") {
        let line = special::face(&o.v);
        return Tale { title: "Time".into(), value: o.v, line, unit: String::new(), steps: o.steps, notes: o.notes, read: s.ask.said.trim_end_matches(['?', '.', ' ']).to_string() };
    }
    let percent = o.u == lex::one("%");
    // Hours or days that nobody typed
    let typed = s.ask.unit.iter().chain(s.facts.iter().filter_map(|f| f.unit.as_ref())).chain(s.facts.iter().filter_map(|f| f.per.as_ref())).any(|u| u.u == lex::one("s"));
    let month = |u: &lex::Unit| u.u == lex::one("month");
    let years = o.u == lex::one("month") && (&o.v / &Rat::from(12)).is_int() && !s.ask.unit.iter().chain(s.facts.iter().flat_map(|f| f.unit.iter().chain(&f.per))).any(month);
    let free = [("days", 86400), ("hours", 3600)].into_iter().find(|(_, k)| !typed && o.u == lex::one("s") && (&o.v / &Rat::from(*k)).is_int());
    let (v, mut unit) = if years { let v = &o.v / &Rat::from(12); let one = v.is_one(); (v, if one { "year" } else { "years" }.to_string()) } else if let Some((n, k)) = free { (&o.v / &Rat::from(k), n.to_string()) } else if percent { (&o.v * &Rat::from(100), "%".to_string()) } else { show.pair(&o.v, &o.u, true) };
    let mut line = num(&v);
    let time = o.u == lex::one("s");
    let money = o.u == lex::one("$");
    if v != crate::numbers::round_to(&v, 4) {
        line = if money || unit != "" && !o.u.is_empty() { format!("≈ {}", crate::numbers::plain(&crate::numbers::round_to(&v, 4))) } else { v.to_string() };
    }
    if money && unit.starts_with("cent") && v >= Rat::from(100) {
        o.notes.push(format!("{} cents are {} euros or dollars", num(&v), num(&(&v / &Rat::from(100)))));
        line = num(&(&v / &Rat::from(100)));
        unit = String::new();
    }
    // Two pizzas for three are 2/3 of one
    if !v.is_int() && solve::thing(&o.u).is_some() && !money && !percent && *v.den() < quod_num::Int::from(13) && !crate::numbers::finite(&v) { line = v.to_string() }
    // Nobody says 465 minutes
    let minutes = !s.facts.iter().any(|f| f.kind == parse::Kind::Clock) && s.facts.iter().any(|f| f.unit.iter().chain(&f.per).any(|u| u.name.starts_with("min")));
    if time && !minutes && s.ask.unit.is_none() && unit.starts_with("minute") && v > Rat::from(119) && v < Rat::from(6000) { line = clock_parts(&o.v); unit = String::new() }
    if time && s.ask.unit.is_none() && unit.starts_with("hour") && v < Rat::one() { line = clock_parts(&o.v); unit = String::new() }
    // 340 pages at 25 a day are read on the 14th day
    let per_day = s.facts.iter().any(|f| f.per.as_ref().is_some_and(|p| p.name.starts_with("day"))) && s.ask.has("need needs take takes");
    if time && !v.is_int() && per_day && unit.starts_with("day") && s.ask.said.to_lowercase().contains("how many days") {
        o.notes.push(format!("Exactly it is {} days: {}. The last day is not a full one.", num(&v), clock_parts(&o.v)));
        line = num(&(&Rat::from(v.floor()) + &Rat::one()));
    } else if time && !v.is_int() && ["week", "day"].iter().any(|n| unit.starts_with(n)) && !unit.is_empty() {
        o.notes.push(format!("That is {}. In whole {unit} it is {}.", clock_parts(&o.v), num(&(&Rat::from(v.floor()) + &Rat::one()))));
    } else if time && !v.is_int() && !unit.is_empty() {
        let parts = clock_parts(&o.v);
        if !crate::numbers::finite(&v) || crate::numbers::round_to(&v, 5) != v { line = parts; unit = String::new() } else { o.notes.push(format!("That is {parts}.")) }
    }
    // Whoever speaks of quarters wants no decimal
    let broken = s.ask.noun.as_deref() == Some("part") && s.facts.iter().any(|f| f.said.contains('/') || !f.said.contains('%'));
    if (broken || s.ask.noun.as_deref() == Some("share")) && o.u.is_empty() { line = v.to_string() }
    let title = if !o.title.is_empty() { o.title.clone() } else if time || o.u == lex::one("month") { "Time".into() } else if s.ask.has("each") { "Each".into() } else { "Result".into() };
    let read = s.ask.said.trim_end_matches(['?', '.', ' ']).to_string();
    Tale { title, value: v, line, unit, steps: o.steps, notes: o.notes, read }
}
/// 13 minutes 20 seconds
fn clock_parts(s: &Rat) -> String {
    let mut left = crate::numbers::round_to(s, 0).to_i64().unwrap_or(0);
    let mut v = vec![];
    for (n, k) in [("day", 86400), ("hour", 3600), ("minute", 60), ("second", 1)] {
        let m = left / k;
        left -= m * k;
        if m > 0 { v.push(format!("{m} {n}{}", if m == 1 { "" } else { "s" })) }
    }
    v.join(" ")
}
#[cfg(test)]
mod tests {
    use super::*;
    fn tale(q: &str) -> Option<Tale> { match read(q) { Heard::Tale(t) => Some(*t), _ => None } }
    #[test]
    fn stories() {
        for (q, a) in [
            ("Mia buys 3 notebooks at 2.40 each and a pen for 1.80. She pays with a 20 euro note. How much change does she get?", "11 euros"),
            ("One third of a class of 27 wears glasses. How many pupils do not wear glasses?", "18 pupils"),
            ("A parking garage costs 2 euros for the first hour and 1.50 for every further hour. How much are 5 hours?", "8 euros"),
            ("Sam and Lily shared 35 marbles. Sam got 5 more than Lily. How many did Lily get?", "15 marbles"),
            ("A school orders 350 pencils. 120 arrive on Monday and 95 on Tuesday. How many are still missing?", "135 pencils"),
            ("We need 45 chairs. There are 6 rows with 6 chairs. How many are missing?", "9 chairs"),
            ("A 250 g pack of butter costs 2.20. What does a kilo cost?", "8.8"),
            ("I bought 3 T-shirts at 12 euros and got 6 euros off. What did I pay?", "30 euros"),
            ("Milk costs 1.20 a litre and rises by 10 cents. What do 3 litres cost now?", "3.9"), ("Pens are sold in packs of 6. A pack costs 4 euros. Tom has 30 euros. How many pens can he buy?", "42 pens"),
            ("A jacket costs 80 euros. The price is reduced by 20 euros. How much do 3 jackets cost now?", "180 euros"), ("A shop has 5 boxes with 12 pencils each. 2 boxes are sold. How many pencils are left?", "36 pencils"),
            ("Tickets cost 8 euros for adults and 2 euros less for children. How much do 2 adults and 3 children pay?", "34 euros"),
            ("Three pizzas are cut into 8 slices each. 5 children eat 4 slices each. How many slices were eaten?", "20 slices"),
            ("Eva buys a coat for 119 euros with a 20 euro voucher. How much does she pay?", "99 euros"),
            ("Tim is 1.52 m tall and grew 6 cm last year. How tall was he a year ago?", "1.46 m"),
            ("A candle burns for 6 hours. I light it at 18:30. When does it go out?", "0:30"),
            ("Emma has 15 more stickers than Lucas. Lucas has 28 stickers. How many stickers does Emma have?", "43 stickers"),
            ("In a zoo there are 9 lions, that is 3 fewer than tigers. How many tigers are there?", "12 tigers"),
            ("A price of 200 euros rises by 10% and then by another 5%. What is it now?", "231 euros"), ("A jacket costs 80 euros. It is reduced by 25% and then by another 10%. What does it cost now?", "54 euros"),
            ("I think of a number, double it, add 6 and halve the result. I get 11. What was it?", "8"), ("Tom has 24 marbles. He gives a quarter to Ann and half of the rest to Ben. How many are left?", "9 marbles"),
            ("A song lasts 4 minutes. How long do 5 songs last?", "20 minutes"), ("Peter has a third of what Paul has. Together they have 60. How much has Paul?", "45"), ("How many 0.3 l glasses from a 5 l keg?", "16 glasses"),
            ("A 10 m rope is cut into pieces of 1.5 m. How many pieces?", "6 pieces"), ("A plumber charges 40 euros call-out and 50 an hour. What do 3 hours cost?", "190 euros"),
            ("Peter earns 2000 euros a month. He spends 40% on rent and 25% on food. How much is left?", "700 euros"), ("A salary of 3000 euros is raised by 5% and then cut by 5%. What is it now?", "2992.5 euros"),
            // Whole packs, the price before a cut, a price of two parts, waits between strokes, and how much more
            ("A pack of 8 rolls costs 2 euros. Tom needs 20 rolls. What does he pay?", "6 euros"), ("A pack of 8 rolls costs 2 euros. Tom needs 24 rolls. What does he pay?", "6 euros"), ("A coat is reduced by 30% and now costs 84 euros. What did it cost?", "120 euros"), ("A price was raised by 5% and is now 84 euros. What was the price?", "80 euros"),
            ("A bottle costs 0.90 plus 0.25 deposit. What do 12 bottles cost?", "13.8"), ("A clock strikes 3 times in 6 seconds. How long does it take to strike 6 times?", "15 seconds"), ("Tom is 5 years old, his uncle is 7 times as old. How much older is his uncle?", "30 years"), ("A cat weighs 4 kg, a dog weighs 5 times as much. How much heavier is the dog?", "16 kg"),
            ("A shop closes at 18:00 and opens 10 hours earlier. When does it open?", "8:00"), ("A shop opens at 9:00 and closes 10 hours later. When does it close?", "19:00"),
            ("A car loses 15% of its value each year. What is a 20000 car worth after 2 years?", "14450"), ("Anna has twice as many books as Ben has pens. Ben has 6 pens. How many books has Anna?", "12 books"),
            // Money goes the other way than the things, a price is for what stands beside it, and who asks for a part wants no sum
            ("A pen costs 2 euros. Anna buys 3 pens and pays with a 10 euro note. How much change does she get?", "4 euros"), ("Tom has 50 euros. He sells 4 books for 9 euros each. How much does he have now?", "86 euros"), ("Tom has 30 euros. He earns 5 euros an hour and works 3 hours. How much does he have now?", "45 euros"),
            ("A farmer has 20 hens. He sells 5 hens at 7 euros each. How much does he earn?", "35 euros"), ("50 tickets were sold for $500. Adults pay $15 and children pay $5. How many child tickets were sold?", "25 tickets"), ("Anna has 5 dogs and 3 birds. How many legs do the birds have?", "6 legs"),
            ("Eggs come in boxes of 6. A box costs 2 euros. Tom needs 20 eggs. How much does he pay?", "8 euros"), ("Pens are sold in packs of 4. Lena needs 10 pens. How many packs does she have to buy?", "3 packs"),
            // The change itself, and which of two words a share belongs to
            ("After a 25% increase a ticket costs 100 euros. How much was the increase?", "20 euros"), ("A rent of 500 euros is raised by 4%. How much is the increase?", "20 euros"), ("A rent of 500 euros is raised by 4%. How much is it after the increase?", "520 euros"), ("A coat costs 80 euros. After a reduction of 10% the price is increased by 20%. What does it cost now?", "86.4 euros"),
        ] {
            assert_eq!(tale(q).map(|t| format!("{} {}", t.line, t.unit).trim().to_string()).as_deref(), Some(a), "{q}");
        }
    }
    /// A sentence too many, a word that changes the sum, or two ways that end in different numbers
    #[test]
    fn no_story() {
        for q in [
            "Tim has 45 marbles. He gives 12 to Lea. How many does Lea have?", "A car drives 150 km in 2 hours. How long would a faster car need for 225 km?",
            "Rice costs 3.20 for 2 kg. Tickets cost 9 euros. What do 5 kg cost?", "A runner does 12 laps of 400 m. Every second one is free. How many km is that?",
            "Three pens and two pencils cost 5.20 euros. What does a pencil cost?", "8 chairs cost 360 euros. The first two are green. What do 5 chairs cost?",
            "12 kids in teams of 5 how many teams are possible", "12 pirates and 3 parrots share a treasure. How many legs?", "12 pirates share 60 coins. Then the captain takes 5. How many coins has a pirate?", "12 pirates share 60 coins. Then the captain loses 5. How many coins has a pirate?",
            // A word that carries a step of its own, and was passed over
            "A tank of 100 l loses 10% on Monday and 10% on Tuesday. How much is left?", "I think of a number. I square it and add 5. I get 30. What is it?", "Tom has 20 marbles. He gives a quarter to Ann and half of the rest to Ben. How many are left?",
            "how long does a stone fall from 80 m", "how many days does a cat sleep 16 hours", "A candle burns 3 hours. How long do 4 candles burn?", "A bus takes 30 minutes to the station. How long do two buses take?",
            "Tom has 2 brothers and each brother has 3 sisters. How many sisters does Tom have?",
            "Ann has 20 euros. She spends 5 on Monday and the same again on Tuesday. How much is left?", "Tom has 15 sweets. He eats 3 and gives as many to Ben. How many are left?", "A shop sells 5 bikes a day, but none on Sunday. How many in a week?",
            "A road of 100 m gets a tree every 10 m on both sides, ends too. How many trees?", "Tom has 40 cards and loses 3 pencils. How many cards does he have left?", "A shop has 5 boxes with 12 pencils each. 2 cars are sold. How many pencils are left?", "A brick weighs 1 kg plus half a brick. What does a brick weigh?",
            "A school has 600 pupils, 48% boys. How many more girls than boys?",
            "A price of 200 euros is raised by 10% and then trimmed by 5%. What is it now?", "A ladder has 15 rungs. I go up 6 rungs, down 2 and up 5. How many rungs are above me?", "There are 32 cards. Each of 4 players gets 7. How many cards remain?",
            "Tom runs 5 km on Monday and 2 km more on every following day. How far does he run on Thursday?", "Two pens and a pencil cost 5 euros. A pencil costs 1 euro. What does a pen cost?", "Of 24 hours I sleep 8 and work 7. How many hours are left?",
            "Oranges cost 3 for 2 euros. How many do I get for 10 euros?", "A pump empties a pool of 9000 litres in 6 hours. How much is in the pool after 2 hours?", "We drove 240 km. That is two thirds of the way. How far is it still?",
            "Ann has 30 euros after giving a third to Tom. How much did Tom get?", "A number increased by 20% is 60. What is it?", "Tom has 50 euros. He finds 4 bottles at 2 euros each. How much does he have now?", "Tom has 30 euros. He mows 4 lawns for 5 euros each. How much does he have now?", "He had 8 kites and sold 3 for 6 dollars each. How much money did he get?",
            "Pens are sold in packs of 4. A pack costs 3 euros. How much does one pen cost?", "Tim has 40% of 200 stamps, Lea the rest. How many more has Lea?",
        ] {
            assert_eq!(tale(q).map(|t| t.line), None, "{q}");
        }
    }
}
