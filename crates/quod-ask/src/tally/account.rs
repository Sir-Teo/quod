//! Every word of a story has its place, or the story gets no answer.
//!
//! A story used to count as understood when all of its numbers were used, and a word that says a step, "mislays 3" or "the same
//! again", could be passed over in silence. Here it is the other way round. [`ENTRIES`] is the one list of what a word can be: a
//! number, a verb, a thing, a step, a time, or something that says nothing for the sum, with the reason. The first entry that
//! takes a word has accounted for it. A word that no entry takes ends the story, and the page names it.
//!
//! Three kinds of proof are asked for ([`How`]). A word that says nothing has to be on a short list. A name is told by its place in
//! the sentence, for a thing may be called anything. A word that says a step is taken out, and the story is worked out once more:
//! if the same comes out, nobody has listened to the word.
use super::lex::{is, measure, plural, singular, Tok, Token, Units};
use super::parse::{self, Fact, Kind, Story, ADJ, BE, DETS, GAIN, LOSE, PLAIN, PREPS};

/// The story as it was typed, beside what was made of it
pub struct Told<'a> {
    words: &'a [Token],
    low: Vec<String>,
    /// Which sentence each word stands in, as [`Fact::line`] counts them
    line: Vec<usize>,
    /// Where the question begins
    asks: usize,
    s: &'a Story,
    a: &'a super::Worked,
    /// The words that the way of working asked about
    seen: parse::Seen,
    /// The answer to the story with another word, or none, in the place of one
    again: &'a Again<'a>,
}
type Again<'a> = dyn Fn(usize, &str) -> Option<(quod_num::Rat, String)> + 'a;
#[cfg_attr(not(test), allow(dead_code))]
enum How {
    /// It says nothing for the sum. Why not
    Nothing(&'static str),
    /// What it is follows from where it stands and from what was made of its sentence
    Place(fn(&Told, usize) -> bool),
    /// It says a step: without it something else comes out, or nothing
    Step,
}
use How::*;
#[cfg_attr(not(test), allow(dead_code))]
struct Entry {
    /// What a word is that this entry takes
    name: &'static str,
    /// The words it is about, or all
    words: &'static str,
    how: How,
    /// A story, and the word in it that this entry accounts for
    example: (&'static str, &'static str),
}

impl Told<'_> {
    /// The word at this place, and nothing for a number, a comma, a stop and beyond the ends
    fn w(&self, k: usize) -> &str {
        match self.words.get(k).map(|x| &x.t) { Some(Tok::Word(_)) => &self.low[k], _ => "" }
    }
    fn prev(&self, k: usize) -> &str { k.checked_sub(1).map_or("", |k| self.w(k)) }
    fn number(&self, k: usize) -> bool { matches!(self.words.get(k).map(|x| &x.t), Some(Tok::Num(..) | Tok::Share(_) | Tok::Times(_) | Tok::Clock(_))) }
    fn number_before(&self, k: usize) -> bool { k > 0 && self.number(k - 1) }
    /// A clause begins here
    fn begins(&self, k: usize) -> bool { k == 0 || k == self.asks || matches!(self.words[k - 1].t, Tok::Comma | Tok::Stop) }
    /// A comma or a stop, or nothing more
    fn ends(&self, k: usize) -> bool { self.words.get(k).is_none_or(|x| matches!(x.t, Tok::Comma | Tok::Stop)) }
    fn asked(&self, k: usize) -> bool { k >= self.asks }
    fn capital(&self, k: usize) -> bool { self.words.get(k).is_some_and(|x| x.raw.starts_with(char::is_uppercase) && matches!(x.t, Tok::Word(_))) }
    /// What was made of the sentence with this word
    fn facts(&self, k: usize) -> impl Iterator<Item = &Fact> {
        let line = self.line[k];
        self.s.facts.iter().filter(move |f| f.line == line)
    }
    /// Is the thing, in one or in many, spoken of before the question?
    fn told(&self, w: &str) -> bool { (0..self.asks).any(|j| same(self.w(j), w)) }
    fn asks_for(&self, list: &str) -> bool { (self.asks..self.words.len()).any(|j| is(self.w(j), list)) }
    fn any(&self, list: &str) -> bool { (0..self.words.len()).any(|j| is(self.w(j), list)) }
    /// Without this word, or with another one there, something else comes out or nothing
    fn heard(&self, k: usize, other: &str) -> bool { (self.again)(k, other).is_none_or(|x| x.0 != self.a.tale.value || x.1 != self.a.tale.unit) }
}
fn same(a: &str, b: &str) -> bool {
    let bare = |w: &str| singular(w.strip_suffix("'s").unwrap_or(w));
    !a.is_empty() && bare(a) == bare(b)
}
/// May it be the name of a thing or of a person, or stand before one?
fn name(w: &str) -> bool {
    !w.is_empty() && !is(w, MEANT) && (is(w, ADJ) || !parse::small(w)) && !is(w, BE) && !w.ends_with("n't")
}
/// On the list of adjectives, and yet a step or an order
const MEANT: &str = "more other extra additional further total average same whole equal identical daily weekly monthly full empty free single final only one free break pause";
/// The words of a name that this one belongs to: from where to where
fn run(t: &Told, k: usize) -> (usize, usize) {
    let part = |j: usize| name(t.w(j)) && t.line[j] == t.line[k] && (parse::verb(t.w(j)).is_none() || t.capital(j) || j == k);
    let (mut a, mut b) = (k, k + 1);
    while a > 0 && !t.begins(a) && part(a - 1) { a -= 1 }
    while !t.ends(b) && part(b) { b += 1 }
    (a, b)
}
/// Names that come in two kinds: who is not one of them is the other
const PAIRS: [[&str; 2]; 9] = [["boy", "girl"], ["man", "woman"], ["adult", "child"], ["good", "bad"], ["right", "wrong"], ["full", "empty"], ["open", "closed"], ["good", "broken"], ["good", "rotten"]];
fn pair(a: &str, b: &str) -> bool {
    let (a, b) = (singular(a), singular(b));
    PAIRS.iter().any(|p| p.contains(&&*a) && p.contains(&&*b) && a != b)
}
/// A name behind a number, an article, a preposition or a verb, or one that begins the clause. What comes next has to show that it
/// was a name: "Ann mislays 3" has a word before its number that may be a verb which nobody knows.
fn named(t: &Told, k: usize) -> bool {
    let x = t.w(k);
    if !name(x) { return false }
    let (a, b) = run(t, k);
    let p = t.prev(a);
    // "20 euros aside" and "3 hours early" are no names of what is counted
    let sum = a > 0 && !is(t.prev(a - 1), DETS) && !x.contains('-') && !is(x, parse::FREE) && matches!(&t.words[a - 1].t, Tok::Num(_, Some(u)) if u.u.contains_key("$") || u.u.contains_key("s"));
    let counted = t.number_before(a) && !sum || a > 1 && t.number(a - 2) && is(p, "more other of");
    let article = is(p, DETS) || p.ends_with("'s");
    let noun = counted || article || is(p, PREPS) && !is(p, "to and") || is(p, "than as other more fewer less same next last equal further additional monthly weekly daily single");
    if parse::verb(x).is_some() && !noun && !t.capital(k) && parse::verb(p).is_none() { return false }
    if beside(t, k) || qualified(t, k, b) { return false }
    if t.capital(k) && k > 0 && !t.begins(k) && !is(p, IS) { return true }
    // "Are dry", "is closed": what they are matters, unless the question is about that or about those who are not
    if is(p, IS) || p == "others" { return (t.asks..t.words.len()).any(|j| same(t.w(j), x) || pair(t.w(j), x) || is(t.w(j), "that") && !t.a.out.u.keys().any(|u| u == "$")) || parts(t) }
    // "6 friends resign", "the cat vanishes": nothing says that the last word is a name as well
    if (a..k).any(|j| plural(t.w(j)) && !t.capital(j)) { return false }
    let place = is(p, PREPS) && p != "and" || t.capital(k) && b - a == 1 || counted && (plural(t.w(b - 1)) || t.w(b - 1).ends_with("children"))
        // Right behind an article there is no verb yet: "a cap 14.50", and "Jo has 6 euros, Ina three times as much"
        || b - a == 1 && t.number(b) && (article || t.capital(k) && k > 0 && t.words[k - 1].t == Tok::Comma);
    let labelled = t.w(b) == "a" && t.capital(b);
    let more = t.number(b) || !labelled && is(t.w(b), "a an the his her their its him them");
    place && t.capital(k) && b - a == 1 || noun && (place || !more) || !more && (t.begins(a) || is(p, "and but or then if when while how many much what which that where to") || parse::verb(p).is_some() || is(p, "has have had"))
}
const IS: &str = "is are was were be been am it's that's he's she's";
/// "50 euros and a voucher": one more thing that nothing is said of, and it may be worth something
fn beside(t: &Told, k: usize) -> bool {
    is(t.prev(k), "a an") && t.prev(k - 1) == "and" && !clause(t, k).any(|j| t.number(j) || parse::verb(t.w(j)).is_some() && acts(t, j)) && (0..t.words.len()).filter(|j| same(t.w(*j), t.w(k))).count() < 2 && !t.a.ways.contains(&"legs")
}
/// "On rainy days": how many of the days these are was not said
fn qualified(t: &Told, k: usize, end: usize) -> bool { (k + 1..=end).any(|j| is(t.w(j), "days nights weeks months mornings evenings")) }
/// "4 of his pens": a part of what is there is not added to it
fn part_of(t: &Told, k: usize) -> bool {
    let part = t.number_before(k) && is(t.w(k + 1), "his her their its my our your the these those them");
    !part || !worked(t, " + ") || t.facts(k).filter(|f| within(t, k, f)).any(|f| f.kind == Kind::Share || f.sign != 0 || f.rel != 0)
}
/// "It weighs 11 kg" when it weighed 5 before: a new weight of the same thing, and not one more
fn anew(t: &Told, k: usize) -> bool {
    let v = parse::verb(t.w(k + 1)).filter(|v| is(v, "weigh cost measure"));
    v.is_some() && !worked(t, "−") && !t.asked(k) && (0..k).any(|j| parse::verb(t.w(j)) == v)
}
/// The question asks for one of the parts that were told: some are red, some are blue, how many are green
fn parts(t: &Told) -> bool {
    (t.asks..t.words.len()).any(|j| name(t.w(j)) && (0..t.asks).any(|i| same(t.w(i), t.w(j)) && (1..4).any(|n| i >= n && is(t.w(i - n), "are is were was others rest"))))
}
/// The unit of the answer, to its powers: "m" to 2 for an area
fn answers(t: &Told, u: &str, power: i32) -> bool { t.a.out.u.len() == 1 && t.a.out.u.get(u) == Some(&power) }
/// What was done on the way to the answer
fn worked(t: &Told, sign: &str) -> bool { t.a.tale.steps.iter().any(|s| s.1.contains(sign)) }
/// Names of what is asked for that say which unit the answer has, and so were heard if it has that one
fn quantity(t: &Told, k: usize) -> bool {
    let u = &t.a.out.u;
    match t.w(k) {
        "amount" => t.prev(k) == "same",
        "money" | "price" | "bill" | "sum" | "total" => answers(t, "$", 1),
        "change" => answers(t, "$", 1) && worked(t, "−"),
        "profit" | "discount" | "interest" | "increase" | "drop" | "raise" | "reduction" | "rise" => (answers(t, "$", 1) || answers(t, "%", 1)) && (worked(t, "−") || worked(t, "/") || worked(t, "×")),
        "speed" | "pace" => u.contains_key("s") && !u.contains_key("$"),
        "area" => answers(t, "m", 2),
        "volume" => answers(t, "m", 3) || answers(t, "l", 1),
        "perimeter" | "circumference" => answers(t, "m", 1) && worked(t, "×"),
        "time" => answers(t, "s", 1) || answers(t, "clock", 1) || answers(t, "month", 1),
        "age" => answers(t, "month", 1),
        "concentration" | "strength" | "mixture" => answers(t, "%", 1),
        "percent" | "percentage" => answers(t, "%", 1),
        "fraction" | "part" | "share" => u.is_empty(),
        _ => false,
    }
}
/// Names that take in others: passengers and pupils are people, hens are birds. Only where the story counts one kind
const KINDS: &str = "people person animal bird thing item piece pupil child student passenger place part tree fruit flower vegetable coin drink meal ticket";
/// What is laid around or on something of a known size
const MATERIAL: &str = "fence fencing carpet wallpaper paint border ribbon wire rope tape skirting hedge edge frame floor wall walls turf lawn";
/// A name in the question has to be one of the story, or to say what kind of number is asked for
fn wanted(t: &Told, k: usize) -> bool {
    let x = t.w(k);
    if !name(x) && !is(x, "total") { return false }
    let kinds = || { let mut v: Vec<&String> = t.s.facts.iter().filter(|f| f.is_amount()).filter_map(|f| f.u.keys().next()).collect(); v.sort(); v.dedup(); v.len() < 3 };
    let (a, b) = run(t, k);
    // "A wall of 12 m by 2.5 m", "a 12 km ride", "3 workers", but not "3 scented pens" after the price of pens
    let sized = t.w(b) == "of" && (b + 1..b + 3).any(|j| t.number(j)) || t.number_before(a) && k + 1 == b || t.prev(a) == "of" && a > 1 && t.number(a - 2);
    // "How much fuel for 350 km": nothing else was said to be in these litres
    let much = t.prev(a) == "much" && b - a == 1 && t.a.out.u.len() == 1 && t.s.facts.iter().all(|f| f.of.is_empty());
    let priced = t.w(b) == "for" && t.number(b + 1);
    let drives = || is(x, "car van truck lorry bus train motorbike") && (0..t.asks).any(|j| is(t.w(j), "drive drives drove driven travel travels"));
    let shape = || is(x, MATERIAL) && t.s.facts.iter().any(|f| matches!(f.kind, Kind::Shape(_)));
    // "How much does Tom pay", and nobody else was named
    let payer = t.capital(k) && b - a == 1 && is(t.prev(k), "does did must will") && is(t.w(k + 1), "pay") && !(1..t.asks).any(|j| t.capital(j) && !t.begins(j)) && !t.s.facts.iter().any(|f| !f.asks && !super::settle::names(f).is_empty());
    payer || t.told(x) || quantity(t, k) || sized || much || priced || drives() || shape() || t.prev(a) == "of" && x == "water" && (answers(t, "m", 3) || answers(t, "l", 1)) || (0..t.asks).any(|j| pair(t.w(j), x)) || is(&singular(x), KINDS) && kinds()
        || is(x, "top end goal ground bottom") && t.asks_for("reach") || is(x, "journey trip flight ride way film drive") && answers(t, "s", 1)
}
/// From the last comma, stop, "and" or "but" to the next one
fn clause(t: &Told, k: usize) -> std::ops::Range<usize> {
    let cut = |j: usize| t.ends(j) || is(t.w(j), "and but then while");
    let a = (0..k).rev().find(|j| cut(*j)).map_or(0, |j| j + 1);
    let b = (k + 1..t.words.len()).find(|j| cut(*j) || *j == t.asks).unwrap_or(t.words.len());
    a..b
}
/// Is this word the verb of its clause, and not a thing of the same name: "last week", "milk costs", "a phone plan", "60 votes"?
fn acts(t: &Told, j: usize) -> bool {
    let (x, p) = (t.w(j), t.prev(j));
    let Some(v) = parse::verb(x) else { return false };
    let bare = x == v && !t.begins(j) && !is(p, "i we you they and") && !plural(p) && parse::verb(p).is_none();
    !(is(p, DETS) || p == "to" || t.number_before(j) || bare || t.begins(j) || x == "last" && measure(&[t.w(j + 1)], false).is_some())
}
/// "Increased by 20% is 60": the share has to have been taken as an increase, and not as a part of something
fn moved(t: &Told, k: usize, v: &str) -> bool {
    !is(v, GAIN) && !is(v, LOSE) || v == "get" || !t.facts(k).any(|f| f.kind == Kind::Share && f.sign == 0 && f.rel == 0 && f.said.contains(" by "))
}
/// "She lost some. How many did she lose": the number that is asked for
fn unknown(t: &Told, k: usize) -> bool {
    let of = |j: usize| if is(t.w(j), "has have had") { Some("have") } else { parse::verb(t.w(j)) };
    if t.asked(k) { return is(t.w(k + 1), "other others") }
    !then_number(t, k, 3) && k > 0 && of(k - 1).is_some_and(|v| (t.asks..t.words.len()).any(|j| of(j) == Some(v)))
}
/// "60 pages to go" are still to come, and no more pages
fn to_come(t: &Told, k: usize) -> bool { t.prev(k) == "to" && k > 2 && (t.number(k - 2) || t.number(k - 3)) && t.ends(k + 1) && worked(t, " + ") }
fn verbs(t: &Told, k: usize) -> bool {
    let Some(v) = parse::verb(t.w(k)) else { return false };
    // "How many are left" is no leaving, and "when is it empty" no emptying
    if is(t.w(k), "left empty") && (t.asked(k) || t.ends(k + 1)) { return false }
    let c = clause(t, k);
    if is(t.prev(k), "a an") && !t.capital(k - 1) { return false }
    if t.prev(k) == "be" && t.prev(k - 1) == "can" { return true }
    if t.asked(k) {
        if is(v, LIGHT) || (0..t.asks).any(|j| parse::verb(t.w(j)) == Some(v)) { return true }
        // "It wins 12 and loses 5. How many does it play": both are played, and no other verb says what is left
        // A tap drips, and how much is lost: both say the same
        if is(v, LOSE) && !t.s.facts.is_empty() && t.s.facts.iter().all(|f| f.asks || is(f.verb, LOSE)) { return true }
        let gone = worked(t, "−");
        return is(v, PLAIN) | is(v, "grow come") && (!gone || t.asks_for("left still now more can")) || is(v, "save earn") && worked(t, "−") || is(v, "fill catch") || is(v, "fit use need") && worked(t, " / ");
    }
    // Whoever shares with a brother has a half: how many take part was not counted
    if is(v, "share split divide") && c.clone().any(|j| j > k && t.w(j) == "with") { return false }
    // The first verb of a clause is what its number does. A clause without a number can only say what the story is about
    if to_come(t, k) { return false }
    if t.prev(k) == "to" || t.w(k + 1) == "some" && unknown(t, k + 1) || t.w(k + 1) == "the" && t.w(k + 2) == "rest" { return true }
    if c.clone().any(|j| t.number(j)) { return !c.clone().take_while(|j| *j < k).any(|j| acts(t, j)) && moved(t, k, v) }
    is(v, SCENE)
}
/// Verbs of a question that ask for what there is
const LIGHT: &str = "need get take cost pay make give go spend buy reach last hold carry leave";
/// What somebody does or wants, where no number goes with it
const SCENE: &str = "want buy go drive start meet share bake cook make need visit like work plan live stop travel";
fn unit(t: &Told, k: usize) -> bool {
    let has = |u: &Units| t.s.ask.u.as_ref() == Some(u) || t.s.facts.iter().any(|f| f.u.keys().chain(f.link.iter().flat_map(|l| l.1.keys())).any(|n| u.contains_key(n)));
    let time = |u: &Units| ["s", "month"].iter().any(|x| u.contains_key(*x)) && t.s.facts.iter().any(|f| f.u.contains_key("s") || f.u.contains_key("month"));
    if t.w(k) == "second" && name(t.w(k + 1)) { return false }
    measure(&[t.w(k)], false).is_some_and(|(u, _)| has(&u.u) || time(&u.u) && (t.prev(k) != "a" || t.heard(k, ""))) || t.prev(k) == "both" || is(t.w(k), "times time") && t.s.facts.iter().any(|f| f.u.contains_key("time"))
}
/// The way of working that gave the answer asks for this word
/// Is this word in the part of the sentence that the fact was made of?
fn looked_at(t: &Told, k: usize) -> bool {
    let line = (!t.asked(k)).then(|| t.line[k]);
    t.seen.iter().any(|(l, w)| *l == line && w == t.w(k))
}
fn within(t: &Told, k: usize, f: &Fact) -> bool { f.said.to_lowercase().split(|c: char| !c.is_alphanumeric()).any(|w| w == t.w(k)) }
/// What was made of the sentence says a direction as well, and it is the one of this word
fn goes(t: &Told, k: usize, way: i32) -> bool {
    let v: Vec<i32> = t.facts(k).filter(|f| within(t, k, f) && (f.sign != 0 || f.rel != 0)).map(|f| if f.rel != 0 { f.rel } else { f.sign }).collect();
    !v.is_empty() && v.iter().all(|s| *s == way)
}
/// So many for each: a fact of this part has a unit such as pens for one box
fn shared(t: &Told, k: usize) -> bool {
    t.asked(k) && worked(t, " / ") || t.facts(k).filter(|f| within(t, k, f)).any(|f| f.u.values().any(|k| *k < 0) || f.soft.is_some() || f.link.is_some())
}
/// "He has 30 after giving 5 away": the 30 are what is left, and only what was there before can be asked for
fn ended(t: &Told, k: usize) -> bool { !clause(t, k).any(|j| j < k && t.number(j)) || t.asks_for("before first start originally") }
/// The number that these words are about stands right behind them
fn then_number(t: &Told, k: usize, far: usize) -> bool { (k + 1..k + 1 + far).any(|j| t.number(j)) }
/// Words that belong to their neighbours and say no step there
fn idiom(t: &Told, k: usize) -> bool {
    let (p, n) = (t.prev(k), t.w(k + 1));
    match t.w(k) {
        "think" => is(p, "i you") && n == "of",
        "worth" => is(p, IS) || t.asked(k),
        "room" => n == "for",
        "board" | "average" => p == "on" || t.w(k) == "average" && n == "speed",
        "noon" | "midday" => is(p, "before after at"),
        "next" => p == "the" && name(n),
        // "10% off everything"
        "everything" => t.facts(k).any(|f| f.kind == Kind::Share && f.sign < 0),
        "around" => t.s.facts.iter().any(|f| matches!(f.kind, Kind::Shape(_))),
        "some" => unknown(t, k),
        "way" => p == "other",
        // One payment, beside so much for each month
        "once" => p == "at" || t.number_before(k) && t.facts(k).any(|f| f.is_amount() && f.per.is_none()),
        "same" => k > 1 && t.w(k - 2) == "at" && n == "time",
        "pocket" => n == "money",
        "money" => p == "pocket",
        "paid" => is(p, "get gets got"),
        // From one number to another
        "up" => clause(t, k).any(|j| t.w(j) == "from") && clause(t, k).any(|j| t.w(j) == "to"),
        "including" => t.asks_for("without before") && then_number(t, k, 1),
        "till" => p == "the",
        "signal" | "pole" | "post" => t.asks_for("pass") && t.any("train"),
        "done" | "finished" => t.asked(k) && worked(t, " / "),
        "late" => t.asks_for("should") && t.a.ways.contains(&"clock"),
        "monthly" | "weekly" | "single" => t.number_before(k) && name(n),
        "only" => t.asked(k) && t.number(k + 1),
        "fit" => t.asked(k) && worked(t, " / "),
        "first" => t.asked(k) && p == "the" && measure(&[n], false).is_some(),
        "last" => measure(&[n], false).is_some(),
        "inside" => t.asks_for("free empty") && is(p, IS),
        "ahead" => t.asked(k) && t.any("gains gain"),
        "back" => t.a.ways.contains(&"snail"),
        "ill" => t.ends(k + 1) && t.w(k + 2) == "that",
        "open" => is(p, "are is") && t.asks_for("all both"),
        _ => false,
    }
}
/// "How far" asks for a length, "2 m tall" says one
fn measured(t: &Told, k: usize) -> bool {
    if t.prev(k) == "as" && t.w(k + 1) == "as" || t.w(k) == "far" && t.prev(k) == "so" { return true }
    if !t.asked(k) { return t.number_before(k) }
    match t.w(k) {
        "long" => answers(t, "s", 1) || answers(t, "month", 1) || answers(t, "m", 1),
        "far" | "high" | "tall" | "deep" | "wide" | "thick" | "away" => answers(t, "m", 1),
        "large" | "big" => answers(t, "m", 2) || answers(t, "%", 1) || answers(t, "$", 1),
        "old" => answers(t, "month", 1),
        "heavy" => answers(t, "kg", 1),
        "warm" | "cold" | "hot" => answers(t, "deg", 1),
        "fast" => t.a.out.u.contains_key("s"),
        "often" => answers(t, "time", 1),
        _ => false,
    }
}
/// Words that say a step of the sum
const STEPS: &str = "more less fewer after before again all each both any none nothing only every per other another others already still left over remaining remainder rest together altogether total up down out off away back extra additional further long wide high tall deep thick old big fast far average maximum minimum whole full empty once daily weekly monthly hourly yearly later ago instead equal equally same half longer shorter taller older younger heavier lighter higher lower cheaper warmer colder cooler bigger smaller larger wider deeper faster until till without except not no never plus minus double now";

/// "He buys 3 pens at 2 euros and returns one": a number without a name may be one of the pens or one euro
fn bare(t: &Told, k: usize) -> bool {
    // "Row 13 is missing" names a row by its number
    if matches!(t.words[k].t, Tok::Num(..)) && !t.asked(k) && name(t.prev(k)) && parse::verb(t.prev(k)).is_none() && is(t.w(k + 1), IS) && !plural(t.prev(k)) && t.words[k].raw.bytes().all(|b| b.is_ascii_digit()) { return true }
    // "Three 2 euro coins" are three times as much
    if t.number(k + 1) && [k, k + 1].iter().all(|j| matches!(t.words[*j].t, Tok::Num(..))) && !worked(t, "×") && !worked(t, " / ") { return true }
    let money = t.s.facts.iter().any(|f| !f.asks && f.u.contains_key("$"));
    let things = t.s.facts.iter().any(|f| !f.asks && f.is_amount() && f.u.len() == 1 && !f.u.contains_key("$") && !f.u.contains_key("s"));
    matches!(t.words[k].t, Tok::Num(..)) && !t.asked(k) && t.ends(k + 1) && !t.w(k - 1).is_empty() && money && things
        && parse::verb(t.prev(k)).or_else(|| parse::verb(t.prev(k - 1)).filter(|_| is(t.prev(k), "away back up down off out"))).is_some_and(|v| !is(v, "cost pay spend save earn charge owe"))
}
/// "He cuts off 3 m twice": what is done twice is neither a double nor a rate
fn repeated(t: &Told, k: usize) -> bool { matches!(t.words[k].t, Tok::Times(_)) && !t.asked(k) && t.ends(k + 1) }
/// "He walks 4 km/h for 3 hours and rests 30 minutes": nobody gets on while he rests, so this time is no part of a way
fn idle(t: &Told, k: usize) -> bool {
    const IDLE: &str = "rest rests rested resting pause pauses paused break breaks wait waits waited stop stops stopped";
    is(t.w(k), IDLE) && !t.asked(k) && answers(t, "m", 1) && t.facts(k).any(|f| f.u.contains_key("s") && f.u.len() == 1 && within(t, k, f))
}
const ENTRIES: &[Entry] = &[
    Entry { name: "a unit", words: "", how: Place(unit), example: ("A boat costs 5 euros per hour. How much do 3 hours cost?", "hour") },
    Entry { name: "as many as before", words: "as many much", how: Place(|t, k| if t.w(k) == "as" { !is(t.w(k + 1), "many much") || t.number_before(k) } else { t.prev(k) != "as" || k > 1 && t.number(k - 2) }), example: ("Tom has twice as many pens as Ann. Ann has 5. How many has Tom?", "as") },
    Entry { name: "an article or a pronoun", words: "the a an this that these those its he his she her they their we our i my me you your him them us there who whose", how: Nothing("it points to what is named"), example: ("A pen costs 2 euros. How much do 3 pens cost?", "a") },
    Entry { name: "a pronoun for what was named", words: "it", how: Place(|t, k| !anew(t, k)), example: ("A box weighs 5 kg. It weighs 2 kg more than a bag. How heavy is the bag?", "it") },
    Entry { name: "a part of something", words: "of", how: Place(part_of), example: ("Tom has 9 pens. 4 of them are red. How many are not red?", "of") },
    Entry { name: "a preposition or a joint", words: "in on at among which to for from with by and but so because since if when while where into onto during than how what", how: Nothing("the names and numbers beside it are read, and it only holds them together"), example: ("A pen costs 2 euros. How much do 3 pens cost?", "how") },
    Entry { name: "a verb that only helps", words: "is are was were be been am do does did has have had will would can could must should may might having being", how: Nothing("the time of a sentence does not change its number"), example: ("A pen costs 2 euros. How much do 3 pens cost?", "do") },
    Entry { name: "a word of politeness or weight", words: "also just already exactly please finally mr mrs", how: Nothing("the sentence says the same without it"), example: ("Tom has 9 pens. He also loses 2. How many are left?", "also") },
    Entry { name: "what strikes", words: "clock bell church tower", how: Place(|t, _| t.a.ways.contains(&"strikes")), example: ("A clock strikes 3 times in 6 seconds. How long does it take to strike 6 times?", "clock") },
    Entry { name: "a part of the price", words: "deposit fee tax surcharge", how: Place(|t, k| t.facts(k).any(|f| f.soft.is_some() && f.said.contains(" plus ") && within(t, k, f))), example: ("A bottle costs 0.90 plus 0.25 deposit. What do 12 bottles cost?", "deposit") },
    Entry { name: "a verb", words: "", how: Place(verbs), example: ("Tom has 9 pens. He loses 2. How many are left?", "loses") },
    Entry { name: "before noon", words: "before", how: Place(|t, k| is(t.w(k + 1), "noon midday lunch")), example: ("A bakery sells 240 rolls before noon and 160 in the afternoon at 0.45 each. How much money does it make?", "before") },
    Entry { name: "a time that is over", words: "after within", how: Place(|t, k| then_number(t, k, 1) || then_number(t, k, 2) && parse::verb(t.w(k + 1)).is_none() || t.w(k + 1) == "how" || ended(t, k) && clause(t, k).any(|j| j > k + 1 && t.number(j)) || is(t.w(k + 1), "a an one") && measure(&[t.w(k + 2)], false).is_some()), example: ("A plant is 5 cm tall and grows 2 cm a week. How tall is it after 3 weeks?", "after") },
    Entry { name: "the order of events", words: "then later afterwards", how: Nothing("steps are worked out in the order in which they are told"), example: ("Tom has 24 pens. He gives a quarter to Ann and then half of the rest to Bob. How many are left?", "then") },
    Entry { name: "a break", words: "break pause", how: Place(|t, k| t.a.ways.contains(&"clock") && (t.any("top plus extra additional") || (0..k).filter(|j| matches!(t.words[*j].t, Tok::Clock(_))).count() > 1)), example: ("A film starts at 20:15 and lasts 90 minutes with a break of 10 minutes on top. When does it end?", "break") },
    Entry { name: "what is free", words: "free", how: Place(|t, k| t.asked(k) && worked(t, "−")), example: ("A cinema has 90 seats. 50 tickets are sold. How many seats are free?", "free") },
    Entry { name: "the time of the question", words: "now today currently", how: Place(|t, k| t.asked(k) || clause(t, k).any(|j| t.number(j))), example: ("Tom has 9 pens. He loses 2. How many has he now?", "now") },
    Entry { name: "what is mixed", words: "add added pour poured mix mixed salt sugar acid alcohol salty strong", how: Place(|t, k| t.asked(k) && t.a.ways.contains(&"mixture") && !(is(t.w(k), "salt sugar acid alcohol") && !is(t.w(k + 1), "solution mixture"))), example: ("How many litres of water do I add to 2 litres of a 30% salt solution to get a 20% solution?", "add") },
    Entry { name: "more of the same", words: "more", how: Place(|t, k| t.number_before(k) && worked(t, " + ") && goes(t, k, 1) && (t.s.facts.len() > 2 || t.s.ask.says("at first")) && t.facts(k).any(|f| f.sign > 0) && t.facts(k).all(|f| f.than.is_empty())), example: ("A shop has 8 crates with 24 bottles each. It gets 3 more crates. How many bottles does it have now?", "more") },
    Entry { name: "a further share", words: "another further additional extra more", how: Place(|t, k| then_number(t, k, 1)), example: ("A jacket costs 80 euros. It is reduced by 25% and then by another 10%. What does it cost now?", "another") },
    Entry { name: "another one of these", words: "another other one", how: Place(|t, k| !t.asked(k) && clause(t, k).any(|j| j > k && t.number(j)) && (!name(t.w(k + 1)) || parse::verb(t.w(k + 1)).is_some()) && measure(&[t.w(k + 1)], false).is_none()), example: ("A tap fills a bath in 12 minutes, another one in 6 minutes. How long do both need?", "another") },
    Entry { name: "a direction down", words: "down off away out thinner thicker shorter lower cheaper colder cooler lighter narrower shallower smaller", how: Place(|t, k| goes(t, k, -1)), example: ("A candle is 20 cm long and burns down 3 cm an hour. How long is it after 2 hours?", "down") },
    Entry { name: "a direction up", words: "up back taller longer higher thicker heavier warmer hotter deeper wider bigger larger", how: Place(|t, k| goes(t, k, 1)), example: ("A plant is 5 cm tall and grew 2 cm taller. How tall is it?", "taller") },
    Entry { name: "so many for each", words: "each everyone everybody every per apiece daily weekly monthly yearly", how: Place(shared), example: ("There are 4 boxes with 6 pens each. How many pens are there?", "each") },
    Entry { name: "all of it", words: "together altogether total all both everything", how: Place(|t, k| t.asked(k) || t.w(k) == "together" && clause(t, k).any(|j| t.number(j))), example: ("Tom has 9 pens and Ann has 4. How many do they have together?", "together") },
    Entry { name: "what is left", words: "left over still remain remains remaining missing", how: Place(|t, k| if t.asked(k) { worked(t, "−") || worked(t, " / ") } else { t.facts(k).any(|f| f.near[1].iter().take(3).any(|w| w == t.w(k)) || f.kind == Kind::Share && within(t, k, f) && t.prev(k) == "is" && t.w(k.saturating_sub(2)) == "what") }), example: ("Tom has 9 pens. He loses 2. How many are left?", "left") },
    Entry { name: "the rest", words: "rest others other remainder remaining", how: Place(|t, k| t.facts(k).any(|f| f.near[0].first().is_some_and(|w| w == "rest") || matches!(f.kind, Kind::Share) && within(t, k, f))), example: ("A box has 20 pens. 5 are red, the rest are blue. How many are blue?", "rest") },
    Entry { name: "equal parts", words: "equal equally same evenly", how: Place(|t, _| worked(t, " / ")), example: ("9 friends share 27 sweets equally. How many does each get?", "equally") },
    Entry { name: "how long, far or large it is", words: "long far high tall deep wide thick large big old heavy warm cold hot fast often away", how: Place(measured), example: ("Tom runs 5 km a day. How far does he run in 4 days?", "far") },
    Entry { name: "until it is so", words: "until empty full enough", how: Place(|t, k| t.asked(k) && (answers(t, "s", 1) || answers(t, "month", 1) || worked(t, " / ") && t.w(k) == "enough")), example: ("A tank of 90 litres loses 3 litres a day. When is it empty?", "empty") },
    Entry { name: "a word that the way of working asks for", words: "", how: Place(looked_at), example: ("A car drives 60 km at 60 km/h and 60 km at 30 km/h. What is the average speed?", "average") },
    Entry { name: "a thing that is counted in every way of working", words: "trip trips crossing crossings leg legs wheel wheels post posts", how: Place(|t, k| t.a.out.u.contains_key(&*singular(t.w(k))) || is(t.w(k), "post posts") && t.asks_for("posts")), example: ("12 cows and 30 chickens, how many legs do they have?", "legs") },
    Entry { name: "a purpose", words: "", how: Place(|t, k| t.prev(k) == "to" && !t.asked(k) && !to_come(t, k) && !clause(t, k).any(|j| j > k && t.number(j)) && !t.number_before(k - 1)), example: ("A group of 14 people wants to cross a river. The boat takes 4 people. How many crossings are needed?", "cross") },
    Entry { name: "an idiom", words: "think worth room board noon midday average next everything around open some once same pocket money paid up including till signal pole post done finished late monthly weekly single only fit first last inside ahead back way ill", how: Place(idiom), example: ("I think of a number, double it and add 5 and get 17. What is the number?", "think") },
    Entry { name: "added or taken off", words: "plus minus", how: Place(|t, k| then_number(t, k, 1) && (goes(t, k, if t.w(k) == "plus" { 1 } else { -1 }) || t.w(k) == "plus" && t.facts(k).all(|f| f.sign >= 0 && f.rel >= 0))), example: ("A radio costs 80 euros plus 20% VAT. What do I pay?", "plus") },
    Entry { name: "a step", words: STEPS, how: Step, example: ("Tom has 9 pens and Ann has 4 more. How many has Ann?", "more") },
    Entry { name: "a name", words: "", how: Place(|t, k| !t.asked(k) && named(t, k)), example: ("Tom has 9 pens. He loses 2. How many are left?", "pens") },
    Entry { name: "a name of the story in the question", words: "", how: Place(|t, k| t.asked(k) && wanted(t, k)), example: ("Tom has 9 pens. He loses 2. How many pens are left?", "pens") },
];

/// What became of the words of a story: each with the entry that took it, or those that nobody took
pub fn account(t: &Told) -> Result<Vec<(usize, &'static str)>, Vec<usize>> {
    let (mut used, mut left) = (vec![], vec![]);
    for k in 0..t.words.len() {
        if !matches!(t.words[k].t, Tok::Word(_)) { if k > 0 && (bare(t, k) || repeated(t, k)) { left.push(k) } continue }
        if idle(t, k) { left.push(k); continue }
        let takes = |e: &&Entry| (e.words.is_empty() || e.words.split_whitespace().any(|w| w == t.w(k))) && match &e.how { Nothing(_) => true, Place(f) => f(t, k), Step => t.heard(k, "") };
        match ENTRIES.iter().find(takes) { Some(e) => used.push((k, e.name)), None => left.push(k) }
    }
    if left.is_empty() { Ok(used) } else { Err(left) }
}
pub fn told<'a>(a: &'a super::Worked, again: &'a Again<'a>) -> Told<'a> {
    let (words, s) = (&a.words[..], &a.story);
    let low = words.iter().map(|x| if let Tok::Word(w) = &x.t { w.clone() } else { String::new() }).collect();
    let mut end = words.len();
    while end > 0 && words[end - 1].t == Tok::Stop { end -= 1 }
    let asks = end.saturating_sub(s.ask.len);
    let (mut line, mut n, mut some) = (vec![], 0, false);
    for (k, x) in words.iter().enumerate() {
        if k == asks && some { n += 1; some = false }
        line.push(n);
        if x.t == Tok::Stop { n += some as usize; some = false } else { some = true }
    }
    let seen = parse::seen(s, |s| for (n, w) in super::ways() { if a.ways.contains(&n) { w(s); } });
    Told { words, low, line, asks, s, a, seen, again }
}
/// A word that says nothing by ENTRIES, or the name of a person or a thing by its place alone: behind an article, or at the beginning,
/// and before a verb, a small word or the end. "Scented" in "5 scented pens", "welds" in "a robot welds 40 joints" and "winter" in
/// "in winter" are none.
pub fn by_place(w: &[&str], k: usize) -> bool {
    let bare = |j: usize| w.get(j).map_or(String::new(), |x| x.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase());
    let act = |x: &str| parse::verb(x).is_some() || is(x, BE) || is(x, "do does did will would can could must should");
    let x = bare(k);
    // What makes, gives or covers so much is a rate, and that is what the patterns take every verb for
    const GIVES: &str = "make makes give gives yield yields cover covers serve serves";
    if ENTRIES.iter().any(|e| matches!(e.how, Nothing(_)) && is(&x, e.words)) || is(&x, GIVES) || x == "it" && is(&bare(k + 1), "take takes") { return true }
    let ends = |j: usize| w[j].ends_with(['.', ',', '?', '!', ';', ':']);
    // "A 12 V battery"
    let sized = k > 2 && is(&bare(k - 3), DETS) && bare(k - 2).starts_with(|c: char| c.is_ascii_digit()) && measure(&[&bare(k - 1)], false).is_some();
    // "250 g of flour": what was weighed or measured out
    let weighed = |at: usize| at > 1 && bare(at - 2).starts_with(|c: char| c.is_ascii_digit()) && measure(&[&bare(at - 1)], false).is_some_and(|m| m.0.u == super::lex::one("kg") || m.0.u == super::lex::one("l"));
    if x == "of" { return weighed(k) }
    let stuff = weighed(if k > 0 && bare(k - 1) == "of" { k - 1 } else { k });
    // "They make 12 pancakes, how many eggs for 40": forty of these
    let made = k > 1 && ends(k) && bare(k - 1).starts_with(|c: char| c.is_ascii_digit()) && is(&bare(k - 2), GIVES);
    name(&x) && !act(&x) && !is(&x, ADJ) && (k == 0 || ends(k - 1) || is(&bare(k - 1), DETS) || sized || stuff || made)
        && (k + 1 == w.len() || ends(k) || act(&bare(k + 1)) || parse::small(&bare(k + 1)))
}
/// The words of a story that stand where its verbs do and are on no list: "They bury half", "Tom gambles away 20"
pub fn strange(words: &[Token]) -> Vec<String> {
    let low: Vec<String> = words.iter().map(|x| if let Tok::Word(w) = &x.t { w.clone() } else { String::new() }).collect();
    let act = |w: &str| parse::verb(w).is_some() || is(w, BE) || is(w, "do does did will would can could must should");
    let thing = |w: &str| !w.is_empty() && !parse::small(w) && !act(w) && !is(w, ADJ) && !is(w, DETS) && !is(w, PREPS) && !is(w, parse::FREE) && measure(&[w], false).is_none() && w.chars().all(char::is_alphabetic);
    let mut out: Vec<String> = vec![];
    let cuts: Vec<usize> = (0..=words.len()).filter(|k| *k == words.len() || matches!(words[*k].t, Tok::Comma | Tok::Stop) || is(&low[*k], "and but then")).collect();
    let mut from = 0;
    for to in cuts {
        let part = &low[from..to];
        // Where a verb is known, the others are names. The verb of a clause stands behind whoever does it
        if !part.iter().any(|w| act(w)) && part.len() > 1 {
            let doer = |k: usize| k > 0 && (is(&part[k - 1], "he she it they i we you who") || thing(&part[k - 1]));
            if let Some(k) = (0..part.len()).find(|k| thing(&part[*k]) && (doer(*k) || *k == 0 && from > 0 && matches!(words[from - 1].t, Tok::Word(_)))) { if !out.contains(&part[k]) { out.push(part[k].clone()) } }
        }
        from = to + 1;
    }
    out
}
/// What to say of a story with words that nobody took
pub fn unheard(w: &[String]) -> String {
    let named = w.iter().take(3).map(|w| format!("“{w}”")).collect::<Vec<_>>().join(", ");
    format!("The numbers of this story fit together, but {named} {} not understood and may change the answer, so there is none. Say it in other words, or leave it out if it does not matter.", if w.len() == 1 { "was" } else { "were" })
}
#[cfg(test)]
mod tests {
    use super::*;
    /// What the entries say of the words of a story, or which words are left
    fn heard(q: &str) -> Result<Vec<(String, &'static str)>, Vec<String>> {
        let Some(a) = super::super::tell(q) else { return Err(vec!["the numbers do not fit".into()]) };
        let again = super::super::again(&a);
        let word = |k: usize| a.words[k].raw.to_lowercase();
        account(&told(&a, &again)).map(|v| v.into_iter().map(|(k, n)| (word(k), n)).collect()).map_err(|v| v.into_iter().map(word).collect())
    }
    /// Every entry has a story in which it is the one that accounts for a word, and says why
    #[test]
    fn every_entry_takes_its_example() {
        let mut faults = vec![];
        for e in ENTRIES {
            let (q, w) = e.example;
            match heard(q) {
                Ok(v) if v.contains(&(w.into(), e.name)) => {}
                Ok(v) => faults.push(format!("{}: {w} in {q} went to {:?}", e.name, v.iter().filter(|x| x.0 == w).collect::<Vec<_>>())),
                Err(v) => faults.push(format!("{}: {v:?} left in {q}", e.name)),
            }
            if let Nothing(why) = e.how { assert!(why.len() > 20 && !e.words.is_empty(), "{} needs a reason and a list", e.name) }
        }
        assert!(faults.is_empty(), "{}", faults.join("\n"));
    }
    /// The second words carry something that no rule heard, although all numbers fit together
    #[test]
    fn a_word_that_nobody_heard_is_named() {
        for (q, w) in [
            ("Tom has 20 marbles. He finds 5 and mislays 3. How many does he have now?", "mislays"),
            ("3 pens cost 6 euros. How much do 5 scented pens cost?", "scented"),
            ("A book has 200 pages. Ann has 60 pages to go. How many pages did she read?", "go"), ("Ann has 50 euros. She puts 20 euros aside. How much can she spend?", "aside"),
            ("A shop has 50 lamps. It sells 12 and recalls 5. How many lamps does it have now?", "recalls"),
            ("A pond has 30 frogs. 8 frogs hop away and 3 return. How many frogs are in the pond?", "hop"),
            ("A trip costs 240 euros for 12 pupils. Two teachers travel free. What does each pupil pay?", "free"),
            ("Ann has 40 euros and a gift card. She buys a book for 12 euros. How much money has she left?", "gift"),
            ("Ann reads 10 pages a day. On rainy days she reads 20. How many pages does she read in 5 days?", "rainy"),
            ("Five friends share a bill of 60 euros, but Tom forgot his wallet. How much does each of the others pay?", "forgot"),
            ("Ann had 24 sweets. She ate 6 and shared the rest with her brother. How many did each get?", "shared"),
            ("There are 12 eggs in a box. Ann boils 5. How many raw eggs are in the box?", "raw"),
            ("Tom has 12 pens. 4 of his pens are Ann's. How many pens are his own?", "of"),
            ("A box weighs 5 kg. Packed with 6 books it weighs 11 kg. How heavy is a book?", "it"),
            ("A plane has 30 rows of 6 seats. Row 13 is missing. How many seats has it?", "13"),
            ("Tom has a 5 euro note and three 2 euro coins. How much money has he?", "three"),
            ("A cinema sells 100 tickets at 10 euros and gives away 20. How much money does it take?", "20"),
            ("A rope is 20 m long. Tom cuts off 3 m twice. How long is it now?", "twice"),
            ("A hiker walks 4 km/h for 3 hours and rests 30 minutes. How far does he walk?", "rests"),
            ("A film starts at 20:15 and lasts 90 minutes with a break of 10 minutes. When does it end?", "break"),
            ("Ann has 30 euros after giving a third to Tom. How much did Tom get?", "after"),
        ] {
            match heard(q) { Err(v) => assert!(v.iter().any(|x| x == w), "{q}: {v:?}"), Ok(_) => panic!("answered: {q}") }
        }
    }
}
