//! Stories in a few sentences as a tally: what there is, what one of each costs or holds, how it changes, and what is asked for.
//!
//! No reader here belongs to one kind of story. [`lex`] finds the numbers with their units, [`parse`] what each of them counts and
//! which verb it stands with, and [`solve`] has a few ways of working, a product, a sum of changes, the way to a goal. A way counts
//! only if every number has a say in its answer ([`heeded`]) and it ends in the unit that was asked for. If two of them end in
//! different numbers, none is right.
mod common;
mod lex;
mod parse;
mod solve;
mod special;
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
/// Stories with a law of nature, or of chance, behind them. Others read these.
const DEEP: &str = "thrown throw dropped halflife gravity pendulum accelerates accelerate acceleration decelerates brakes resistor resistors resistance voltage volts volt amps ampere parallel probability odds dice coin deck compound compounded depreciates lever density pressure kwh watts watt power energy tax bracket mortgage loan apr scale map triangle circle radius diameter circumference carbon isotope radioactive decays decay doubling permutations combinations arrange arranged random randomly ways graph vertices edges faces molar naoh hcl colours colors inflation";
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
    let mut v: Vec<(&'static str, Way)> = vec![("chain", solve::chain), ("goal", solve::goal), ("state", solve::state)];
    v.extend(special::WAYS.iter().chain(common::WAYS).copied());
    v
}
pub fn read(t: &str) -> Option<Tale> {
    if t.len() > 700 || t.split_whitespace().count() < 7 || t.contains(['=', '[', '{', '^', '\\', ';']) { return None }
    let low = t.to_lowercase();
    // The train is longer than the signal, but not than the bridge
    if low.contains("train") && (low.contains("bridge") || low.contains("tunnel")) && low.contains(" long") { return None }
    // A loan without interest is only shared out
    let plain = low.contains("instalment") && !low.contains(['%']) && !low.contains("interest") && !low.contains("percent");
    if DEEP.split(' ').filter(|w| !(plain && *w == "loan")).any(|w| low.split(|c: char| !c.is_alphanumeric()).any(|x| x == w)) || low.contains(" a die") || low.contains("through a ") || low.contains("half life") || low.contains("half-life") { return None }
    // "How long would a faster car need": how much faster is not said
    if low.rsplit(['.', ',']).next().is_some_and(|q| { let w: Vec<&str> = q.split_whitespace().collect(); w.windows(3).any(|x| matches!(x[0], "a" | "an" | "another") && x[1].ends_with("er") && lex::is(x[1], "faster slower bigger smaller larger heavier lighter longer shorter older younger cheaper stronger weaker taller better deeper wider") && x[2].chars().all(char::is_alphabetic)) }) { return None }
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
    let words = lex::lex(&spoken(t))?;
    let s = parse::story(&words)?;
    // One number alone gives no other one, and nothing is divided by zero
    let count = words.iter().filter(|w| !matches!(w.t, lex::Tok::Word(_) | lex::Tok::Comma | lex::Tok::Stop)).count();
    let known: usize = s.facts.iter().map(|f| 1 + f.link.is_some() as usize + matches!(f.kind, parse::Kind::Shape(_)) as usize).sum();
    if s.facts.is_empty() || count.max(known) < 2 && !(s.facts[0].kind == parse::Kind::Share && s.facts[0].per.is_some() && s.ask.has("full")) && !s.facts.iter().any(|f| f.has("all") && f.has("but")) || s.facts.iter().any(|f| f.v.is_zero() && f.u != lex::one("deg") && f.kind != parse::Kind::Clock) { return None }
    // How long it rained belongs to no other time, and hours are no part of a cake
    if s.facts.iter().any(|f| lex::is(f.verb, "rain snow") && f.u == lex::one("s")) && !s.ask.has("rain rained snow snowed water") { return None }
    if s.facts.iter().any(|f| f.kind == parse::Kind::Share) && s.facts.iter().all(|f| f.kind == parse::Kind::Share || f.u == lex::one("s") && f.is_amount()) && s.ask.has("much left") { return None }
    // What is not is known to one way of working only
    let mut found: Vec<Out> = if s.ask.not { vec![("state", solve::state as Way)] } else { ways() }.into_iter().filter_map(|(n, w)| w(&s).filter(|o| (n != "state" || !echo(o, &s)) && (matches!(n, "legs of a way" | "snail" | "relations" | "packs" | "third piece" | "break even") || heeded(w, &s, o)))).collect();
    let mut o = found.pop()?;
    if found.iter().any(|x| x.v != o.v || x.u != o.u) { return None }
    // How long it takes is a time, and not the way that is made in it
    if s.ask.said.to_lowercase().contains("how long ") && s.ask.has("take takes need needs") && ![lex::one("s"), lex::one("month")].contains(&o.u) { return None }
    if let Some(x) = found.into_iter().next() { o = x }
    // What each person pays is not what all of them pay
    if o.title == "Altogether" && s.ask.words.windows(2).any(|w| lex::is(&w[0], "each every") && lex::is(&w[1], "person child man woman boy girl pupil student guest visitor friend passenger adult member family")) { return None }
    let show = Show(&s);
    // "After how many weeks can he buy it": when a week is over
    let whole = s.ask.says("after how many") || s.ask.says("how many") && s.ask.has("can until");
    // Whoever saves 15 a week has the money at the end of a week
    let saved = || s.facts.iter().filter(|f| f.verb == "save" && s.ask.unit.is_none()).find_map(|f| f.per.as_ref());
    if let Some(x) = s.ask.unit.as_ref().filter(|_| whole).or_else(saved).filter(|x| x.u == o.u) {
        let v = &o.v / &x.size;
        if !v.is_int() && s.facts.iter().any(|f| f.per.as_ref().is_some_and(|p| p.size == x.size && p.u == x.u)) {
            let up = &Rat::from(v.floor()) + &Rat::one();
            o.notes.push(format!("It would be {} exactly, and so it is enough after {}.", num(&v), num(&up)));
            o.v = &up * &x.size;
        }
    }
    // People and boxes come in whole numbers
    if let (Some(n), false) = (solve::thing(&o.u).filter(|n| *n != "%"), o.v.is_int()) {
        let fits = s.ask.has("can could possible formed form filled full complete whole") || s.ask.has("over") || s.ask.says("do i get") || s.ask.says("do you get") || s.ask.says("do we get");
        let whole = Rat::from(o.v.floor());
        if let ([a, b], true) = (&s.facts[..], o.round != 0 && fits && s.ask.has("left remain remains over")) {
            if a.is_amount() && b.rate() && b.u.get(n) == Some(&-1) { o.notes.push(format!("{} are left over.", show.text(&(&a.v - &(&whole * &b.v)), &a.u))) }
        }
        if let Some((x, _)) = s.facts[0].link.as_ref().filter(|l| l.1 == o.u && o.round != 0 && s.ask.has("over remain remains")) { o.notes.push(format!("{} are left over.", show.text(&(x - &(&whole * &s.facts[0].v)), &o.u))) }
        if o.round != 0 && fits { o.notes.push(format!("{} fit exactly, so {} whole ones.", num(&o.v), num(&whole))); o.v = whole }
        else if o.round != 0 { o.notes.push(format!("It would be {} exactly, so {} are needed.", num(&o.v), num(&(&whole + &Rat::one())))); o.v = &whole + &Rat::one() }
        else if lex::is(n, "person child man woman boy girl pupil student guest passenger adult car ticket visitor animal") { return None }
    }
    o.notes.extend(s.notes.iter().cloned());
    o.notes.dedup();
    Some(finish(o, &show, &s))
}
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
    let free = [("days", 86400), ("hours", 3600)].into_iter().find(|(_, k)| !typed && o.u == lex::one("s") && (&o.v / &Rat::from(*k)).is_int());
    let (v, mut unit) = if let Some((n, k)) = free { (&o.v / &Rat::from(k), n.to_string()) } else if percent { (&o.v * &Rat::from(100), "%".to_string()) } else { show.pair(&o.v, &o.u, true) };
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
    use super::read;
    #[test]
    fn stories() {
        for (q, a) in [
            ("Mia buys 3 notebooks at 2.40 each and a pen for 1.80. She pays with a 20 euro note. How much change does she get?", "11 euros"),
            ("One third of a class of 27 wears glasses. How many pupils do not wear glasses?", "18 pupils"),
            ("A parking garage costs 2 euros for the first hour and 1.50 for every further hour. How much are 5 hours?", "8 euros"),
            ("Sam and Lily shared 35 marbles. Sam got 5 more than Lily. How many did Lily get?", "15 marbles"),
            ("We need 45 chairs. There are 6 rows with 6 chairs. How many are missing?", "9 chairs"),
            ("A 250 g pack of butter costs 2.20. What does a kilo cost?", "8.8"),
            ("I bought 3 T-shirts at 12 euros and got 6 euros off. What did I pay?", "30 euros"),
            ("Eva buys a coat for 119 euros with a 20 euro voucher. How much does she pay?", "99 euros"),
            ("Tim is 1.52 m tall and grew 6 cm last year. How tall was he a year ago?", "1.46 m"),
            ("A candle burns for 6 hours. I light it at 18:30. When does it go out?", "0:30"),
            ("Emma has 15 more stickers than Lucas. Lucas has 28 stickers. How many stickers does Emma have?", "43 stickers"),
            ("In a zoo there are 9 lions, that is 3 fewer than tigers. How many tigers are there?", "12 tigers"),
        ] {
            assert_eq!(read(q).map(|t| format!("{} {}", t.line, t.unit).trim().to_string()).as_deref(), Some(a), "{q}");
        }
    }
    /// A sentence too many, a word that changes the sum, or two ways that end in different numbers
    #[test]
    fn no_story() {
        for q in [
            "Tim has 45 marbles. He gives 12 to Lea. How many does Lea have?", "A car drives 150 km in 2 hours. How long would a faster car need for 225 km?",
            "Rice costs 3.20 for 2 kg. Tickets cost 9 euros. What do 5 kg cost?", "A runner does 12 laps of 400 m. Every second one is free. How many km is that?",
            "Three pens and two pencils cost 5.20 euros. What does a pencil cost?", "8 chairs cost 360 euros. The first two are green. What do 5 chairs cost?",
            "12 kids in teams of 5 how many teams are possible",
        ] {
            assert_eq!(read(q).map(|t| t.line), None, "{q}");
        }
    }
}
