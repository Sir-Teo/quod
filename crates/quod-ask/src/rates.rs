//! One rate and one question about it: "A cyclist covers 5 km in 25 minutes. How long will 8 miles take her?" So much of one thing
//! goes with so much of another, and what is asked is how much goes with a third amount.
//!
//! Every sentence is read by itself: one gives the rate, one may say how much there was at the beginning. Each number has to be used,
//! and every word is a verb that keeps such a rate, a word that says nothing here, or a name that was heard before. A word on no list
//! may change the meaning ("uphill", "with a flat tyre", "the first"), and then nothing is answered.
use crate::story::{digits, singular};
use crate::teller::Pair;
use quod_area::unit::{self, Dim};
use quod_num::Rat;

/// Verbs of which twice as much takes twice as long, costs twice as much and so on
const VERBS: &str = "drive drives drove driving go goes went going travel travels run runs ran running walk walks cycle cycles ride rides swim swims jog jogs fly flies sail sails cover covers covered move moves crawl crawls climb climbs hike hikes roll rolls row rows \
    cost costs leaked grown risen shrunk fallen burned burnt earned delivered produced travelled lost needed paid charged grew fell pay pays charge charges earn earns make makes made making get gets save saves use uses used need needs needed consume consumes take takes took burn burns eat eats drink drinks give gives produce produces print prints type types read reads write writes correct corrects mark marks \
    fill fills pump pumps deliver delivers filled emptied flow flows lose loses drip drips leak leaks dig digs lay lays paint paints pack packs sew sews knit knits bake bakes build builds pick picks sell sells weigh weighs contain contains hold holds have has beat beats blink blinks turn turns spin spins \
    grow grows shrink shrinks melt melts sink sinks rise rises fall falls drop drops gain gains empty empties drain drains do does manage manages process processes scan scans load loads download downloads upload uploads copy copies serve serves wash washes clean cleans cut cuts mow mows plant plants work works last lasts rent rents hire hires buy buys bought put puts evaporate evaporates tick ticks breathe breathes is are was were =";
const UP: &str = "grow grows rise rises gain gains get gets save saves earn earns climb climbs fill fills";
const DOWN: &str = "burn burns shrink shrinks melt melts sink sinks fall falls drop drops lose loses use uses leak leaks drain drains drip drips eat eats drink drinks need needs consume consumes evaporate evaporates empty empties";
/// What a thing had, was or held before the rate worked on it
const LEVEL: &str = "is are was has have had holds hold contains contain measures begins starts with at of";
/// Words that say nothing where one rate is all that there is
const FILL: &str = "a an the is are was were be been do does did will would can could must should shall may it he she they we i you one this that these those them her him us me my your his their its our there here in for of to at on by with and per every each then now if so when from until \
    altogether total same rate speed pace way distance time trip journey route route's distances money amount price long far much many approximately please exactly about only constant steady steadily constantly average normally usually always";
/// Ten eggs boil as long as five, and between three strokes there are only two waits: no rate
const NO_RATE: &str = "boil boils boiled boiling fry fries fried steam steams steamed dry dries dried hatch hatches hatched soak soaks soaked strike strikes struck chime chimes chimed toll tolls tolled ring rings rang flash flashes flashed";
/// What is bought or laid by its length. Of anything else a length is its size: a 30 cm cake is no length of cake, and needs more
/// than one and a half times what a 20 cm cake needs
pub(crate) const LONG: &str = "rope ribbon cable wire cloth fabric pipe string yarn wood thread tape road path track fence fencing wall hedge street trail trench tunnel line hose border curtain carpet timber plank gutter rail chain";
/// Things that hold what is counted: a book of 320 pages, an 8 hour shift
const HOLDERS: &str = "book novel text document tank pool bath bathtub bottle bucket barrel trip journey way route distance shift stretch job";
const TURNS: &str = "not no never than less fewer more only except without twice all none both if when until about how what which who another half or extra least most uphill downhill first second other own old new full empty dozen dozens score gross couple double doubles doubled triple triples tripled quadruple quadruples halve halves halved";

fn is(list: &str, w: &str) -> bool {
    list.split_whitespace().any(|x| x == w)
}
/// A name that somebody may give to a thing, of a few plain words
pub(crate) fn name(w: &[&str]) -> bool {
    w.len() < 5 && w.iter().all(|w| w.chars().all(|c| c.is_alphabetic() || c == '-' || c == '\'') && !is(TURNS, w))
}
pub(crate) fn one(w: &str) -> &str {
    match w { "people" | "persons" => "person", "men" => "man", "women" => "woman", "loaves" => "loaf", "boxes" => "box", w => singular(w) }
}
#[derive(Clone, PartialEq, Debug)]
pub(crate) enum Kind {
    Of(Dim),
    Money(String),
    /// What is counted
    Thing(String),
    Bare,
}
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct Amount {
    pub n: Rat,
    pub kind: Kind,
    pub unit: String,
    /// The flour of "300 g of flour"
    pub what: String,
}
impl Amount {
    /// "150 km", and the number alone of what is counted
    pub fn show(&self) -> String {
        let n = self.number();
        match self.kind { Kind::Of(_) => format!("{n} {}", self.unit), _ => n }
    }
    pub fn number(&self) -> String {
        if self.n.is_int() || crate::numbers::finite(&self.n) { crate::numbers::plain(&self.n) } else { format!("({})", self.n) }
    }
    pub fn is(&self, u: &str) -> bool {
        matches!((&self.kind, unit::unit(u)), (Kind::Of(d), Some(u)) if *d == u.dim)
    }
    /// How many times `o` goes into it
    fn over(&self, o: &Amount) -> Option<Rat> {
        if o.n.is_zero() { return None }
        Some(match (&self.kind, &o.kind) { (Kind::Of(_), Kind::Of(_)) => self.n.clone() * unit::unit(&self.unit)?.factor / (o.n.clone() * unit::unit(&o.unit)?.factor), _ => self.n.clone() / o.n.clone() })
    }
}
#[derive(Clone, PartialEq, Debug)]
pub(crate) enum Tok {
    Is(Amount),
    Word(String),
}
impl Tok {
    fn word(&self) -> &str {
        if let Tok::Word(w) = self { w } else { "" }
    }
    fn amount(&self) -> Option<&Amount> {
        if let Tok::Is(a) = self { Some(a) } else { None }
    }
}
/// The unit that these words begin with, and how many of them it takes: "km", "square metres", "m2"
fn unit_of(w: &[String]) -> Option<(String, usize)> {
    // Words that are units somewhere and mean something else behind most numbers
    const NOT: &str = "in at a as to per is on of for by or and am bar bars stone stones point points hand hands rod rods chain chains barrel barrels each it he she we i times time turn turns do be min's";
    let first = w.first().filter(|w| !is(NOT, w))?;
    if matches!(&**first, "square" | "sq" | "cubic") {
        let u = format!("{first} {}", w.get(1)?);
        return unit::unit(&u).map(|_| (u, 2));
    }
    let u = match &**first { "m2" | "m²" | "sqm" => "m^2", "m3" | "m³" => "m^3", "cm2" => "cm^2", "cm3" => "cm^3", "hrs" | "hr" => "hours", "l" => "litres", "w" => "W", "v" => "V", "amps" => "A", "kw" => "kW", "kwh" => "kWh", "wh" => "Wh", "mah" => "mAh", "ah" => "Ah", "ma" => "mA", "n" => "N", "j" => "J", "kj" => "kJ", "ω" => "ohm", u => u };
    unit::unit(u).filter(|u| u.zero.is_zero() && u.coin.is_none() && u.pi == 0 && u.root == 1).map(|_| (u.to_string(), 1))
}
/// Behind a number a large A is the ampere, and a small one an article. In the same way kN are kilonewtons and kn knots
pub(crate) fn small(t: &str) -> String {
    let v: Vec<&str> = t.split(' ').collect();
    v.iter().enumerate().map(|(k, x)| if k > 0 && x.trim_end_matches(['.', ',', '?']) == "A" && v[k - 1].ends_with(|c: char| c.is_ascii_digit()) { x.replace('A', "amps") } else if x.trim_end_matches(['.', ',', '?']) == "kN" { x.replace("kN", "kilonewtons") } else { x.to_lowercase() }).collect::<Vec<_>>().join(" ")
}
/// The words of a sentence with every number and its unit as one, and "km/h" as "km per hour"
pub(crate) fn tokens(t: &str, money: bool) -> Vec<Tok> {
    let mut w: Vec<String> = vec![];
    let t = small(t).replace(['\u{2019}'], "'").replace("8-hour", "8 hour").replace("what's", "what is").replace("how's", "how is").replace("per cent", "percent").replace("1/2 an hour", "0.5 hours").replace("half an hour", "0.5 hours").replace("an hour and a half", "1.5 hours").replace("quarter of an hour", "15 minutes").replace("and a half hours", ".5 hours").replace(" .5 hours", ".5 hours");
    for x in t.split_whitespace() {
        let comma = x.ends_with(',');
        let x = x.trim_matches([',', '"', '(', ')', ';', ':', '?', '!']).trim_end_matches('.');
        if x.is_empty() { continue }
        // 5 percent, and the "5 x 4 m" and "5x4 m" of a room
        if let Some(n) = w.last_mut().filter(|n| x == "percent" && unit::number(n).is_some()) { n.push('%'); continue }
        if let Some((a, b)) = x.split_once('x').filter(|(a, b)| unit::number(a).is_some() && b.starts_with(|c: char| c.is_ascii_digit())) {
            let cut = b.find(char::is_alphabetic).unwrap_or(b.len());
            w.extend([a, "x", &b[..cut], &b[cut..]].iter().filter(|x| !x.is_empty()).map(|x| x.to_string()));
            continue;
        }
        let x = [("€", "euros"), ("$", "dollars"), ("£", "pounds-sterling")].iter().find_map(|(s, n)| x.strip_prefix(s).or(x.strip_suffix(s)).map(|r| format!("{r} {n}"))).unwrap_or(x.into());
        for x in x.split(' ') {
            let cut = x.find(|c: char| !c.is_ascii_digit() && !matches!(c, '.' | ',')).unwrap_or(x.len());
            // 45m, 90km/h, 8-hour, and not 1:43 or 14:25
            if cut > 0 && cut < x.len() && !x[cut..].starts_with([':', '/', '%', 'x']) { w.extend([x[..cut].to_string(), x[cut..].trim_start_matches('-').to_string()]) } else { w.push(x.into()) }
        }
        if comma { w.push(",".into()) }
    }
    // kilometres per hour in one word, and a unit over another
    let w: Vec<String> = w.into_iter().flat_map(|x| match &*x {
        "mph" => vec!["miles".into(), "per".into(), "hour".into()],
        "kph" | "kmh" => vec!["km".into(), "per".into(), "hour".into()],
        _ => match x.split_once('/').filter(|(a, b)| (a.is_empty() || unit::unit(a).is_some()) && !a.starts_with(|c: char| c.is_ascii_digit()) && unit_of(&[b.to_string()]).is_some()) { Some((a, b)) => [a, "per", if b == "h" { "hour" } else { b }].iter().filter(|x| !x.is_empty()).map(|x| x.to_string()).collect(), None => vec![x] },
    }).collect();
    let mut out: Vec<Tok> = vec![];
    let mut k = 0;
    while k < w.len() {
        let n = if w[k] == "1/2" || w[k] == "1/3" || w[k] == "1/4" || w[k] == "3/4" || w[k] == "2/3" { unit::number(&w[k]) } else { unit::typed(&w[k]).filter(|_| w[k].starts_with(|c: char| c.is_ascii_digit())).and_then(|e| e.as_rat()) };
        // "per hour", "an egg", "one test": one of them
        let single = matches!(&*w[k], "a" | "an" | "per" | "every" | "each" | "one") && (unit_of(&w[k + 1..]).is_some() || w.get(k + 1).is_some_and(|x| x == "month"));
        if n.is_none() && !single && w[k] != "one" {
            if let Some(p) = w[k].strip_suffix('%').and_then(unit::number) { out.push(Tok::Is(Amount { n: p, kind: Kind::Of(unit::NONE), unit: "%".into(), what: String::new() })) } else { out.push(Tok::Word(w[k].clone())) }
            k += 1;
            continue;
        }
        if single && matches!(&*w[k], "per" | "every" | "each") { out.push(Tok::Word("per".into())) }
        let n = n.unwrap_or(Rat::from(1));
        k += 1;
        let coin = w.get(k).and_then(|u| match &**u { "euro" | "euros" => Some("euros"), "dollar" | "dollars" => Some("dollars"), "pounds-sterling" => Some("pounds"), "pounds" | "pound" if money => Some("pounds"), _ => None });
        let mut a = if let Some(c) = coin {
            k += 1;
            Amount { n, kind: Kind::Money(c.into()), unit: c.into(), what: String::new() }
        } else if let Some((u, m)) = unit_of(&w[k..]) {
            k += m;
            Amount { n, kind: Kind::Of(unit::unit(&u).map_or(unit::NONE, |u| u.dim)), unit: u, what: String::new() }
        } else if let Some(x) = w.get(k).filter(|x| x.chars().all(|c| c.is_alphabetic() || c == '-') && !is(FILL, x) && !is(VERBS, x) && !is(TURNS, x) || matches!(&***x, "times" | "turns" | "beats" | "drops" | "drips" | "prints" | "copies" | "rows" | "loads" | "packs" | "rides" | "runs" | "drinks" | "tests" | "marks" | "month" | "months")) {
            k += 1;
            Amount { n, kind: Kind::Thing(one(x).into()), unit: String::new(), what: String::new() }
        } else {
            Amount { n, kind: Kind::Bare, unit: String::new(), what: String::new() }
        };
        // "2 hours and 20 minutes" is one length of time
        if let (Kind::Of(d), Some(Tok::Is(b))) = (&a.kind, out.iter().rev().find(|t| t.word() != "and")) {
            let near = matches!(out.last(), Some(Tok::Is(_))) || matches!(&out[..], [.., Tok::Is(_), Tok::Word(w)] if w == "and");
            if near && b.kind == Kind::Of(*d) && *d == unit::made("s") {
                if let (Some(x), Some(y)) = (unit::unit(&b.unit), unit::unit(&a.unit)) {
                    if x.factor > y.factor {
                        a.n = a.n + b.n.clone() * x.factor / y.factor;
                        while out.last().is_some_and(|t| t.amount().is_none()) { out.pop(); }
                        out.pop();
                    }
                }
            }
        }
        // "300 g of flour", "250 g sugar"
        if matches!(a.kind, Kind::Of(_)) && !a.is("s") {
            let of = w.get(k).is_some_and(|x| x == "of") as usize;
            let plain = |x: &&String| x.chars().all(char::is_alphabetic) && x.len() > 2 && !is(FILL, x) && !is(VERBS, x) && !is(TURNS, x) && !is(SHAPES, x) && !matches!(&***x, "what" | "times" | "through" | "throws" | "casts" | "wide" | "left" | "after" | "apart" | "away" | "over" | "during" | "within");
            if let Some(x) = w.get(k + of).filter(plain) {
                a.what = one(x).into();
                k += of + 1;
            }
        }
        // The unit behind the last of them is that of both: "5 by 4 m", "6 and 3 ohm"
        if let [.., Tok::Is(b), Tok::Word(l)] = &mut out[..] {
            if b.kind == Kind::Bare && matches!(a.kind, Kind::Of(_)) && matches!(&**l, "by" | "x" | "and" | "to") { (b.kind, b.unit) = (a.kind.clone(), a.unit.clone()) }
        }
        out.push(Tok::Is(a));
    }
    out
}
const SHAPES: &str = "long tall high deep thick wide heavy full large old";
#[derive(Clone, Debug)]
struct Rate {
    a: Amount,
    b: Amount,
    up: bool,
    down: bool,
}
#[derive(Default, Clone, Debug)]
struct Heard {
    rates: Vec<Rate>,
    level: Option<(Amount, bool)>,
    /// "She works 6 hours on Saturday": how much of it is asked about
    given: Option<Amount>,
    /// "She works 38 hours a week": how much of the longer time is spent on it
    shift: Option<(Amount, Amount)>,
    /// Whom and what the sentences speak of
    names: Vec<String>,
}
impl Heard {
    /// Words before the verb: a pronoun or somebody with a name
    fn who(&mut self, w: &[&str]) -> bool {
        let own: Vec<&str> = w.iter().copied().filter(|w| !is(FILL, w)).collect();
        if !name(w) && !w.iter().all(|w| is(FILL, w)) || own.len() > 3 { return false }
        self.names.extend(own.iter().map(|w| one(w).to_string()));
        true
    }
    fn clause(&mut self, c: &[Tok]) -> Option<()> {
        let c = match c { [Tok::Word(w), r @ ..] if matches!(&**w, "and" | "but" | "," | "if" | "then" | "suppose") => r, c => c };
        let at: Vec<usize> = (0..c.len()).filter(|k| c[*k].amount().is_some()).collect();
        let words = |v: &[Tok]| v.iter().map(|t| t.word().to_string()).filter(|w| !w.is_empty() && w != ",").collect::<Vec<String>>();
        let amount = |k: usize| c[k].amount().cloned();
        // "150 ml 5 times a day" is 750 ml a day
        if let [i, j, _] = at[..] {
            if let (Some(a), Some(n)) = (amount(i), amount(j).filter(|n| n.kind == Kind::Thing("time".into()))) {
                let once = Amount { n: a.n.clone() * n.n, ..a };
                return self.clause(&[&c[..i], &[Tok::Is(once)], &c[i + 1..j], &c[j + 1..]].concat());
            }
        }
        // "Every student needs 3 notebooks"
        if let ([i], [Tok::Word(e), Tok::Word(n), Tok::Word(v), ..]) = (&at[..], c) {
            if matches!(&**e, "every" | "each" | "per") && is(VERBS, v) && name(&[n]) && !is(FILL, n) && words(&c[3..]).iter().all(|w| is(FILL, w)) {
                self.rates.push(Rate { a: amount(*i)?, b: Amount { n: Rat::from(1), kind: Kind::Thing(one(n).into()), unit: String::new(), what: String::new() }, up: false, down: false });
                return Some(());
            }
        }
        match at[..] {
            [i, j] => {
                let (left, mid, right) = (words(&c[..i]), words(&c[i + 1..j]), words(&c[j + 1..]));
                // In "a pack of 6 eggs" it is a name
                let verb = |v: &[String]| (0..v.len()).rfind(|k| is(VERBS, &v[*k]) && !(*k > 0 && matches!(&*v[k - 1], "a" | "an" | "the")));
                let (l, m) = (verb(&left), verb(&mid));
                let v = l.map(|k| left[k].clone()).or(m.map(|k| mid[k].clone()));
                let link = mid.iter().any(|w| matches!(&**w, "in" | "for" | "per" | "every" | "each" | "at" | "on" | "with" | "within" | "over" | "=" | "from" | "worth"));
                // "15 euros a month" has nothing between the two
                // "A clock strikes 3 times in 6 seconds": from the first to the last there are two waits, and a verb that nobody knows may be such a one
                if v.is_none() && !left.is_empty() && amount(i).is_some_and(|a| a.kind == Kind::Thing("time".into())) { return None }
                if v.is_none() && !link && !(mid.is_empty() && c[j - 1].amount().is_some()) || v.is_none() && !left.is_empty() && !link { return None }
                let who: Vec<&str> = left[..l.unwrap_or(left.len())].iter().map(String::as_str).collect();
                // "a pack of 6 eggs costs 2.10", "it needs about 3 litres": behind the verb only words that say nothing
                let small = |w: &String| is(FILL, w) || matches!(&**w, "pack" | "box" | "bag" | "recipe" | "within" | "over" | "during" | "=" | "worth" | "equals" | "lasts" | "last" | "enough" | "roughly");
                // "We rent a boat for 12 euros an hour"
                let mut behind: Vec<&str> = left[l.map_or(left.len(), |k| k + 1)..].iter().map(String::as_str).collect();
                if let (Some("rent" | "rents" | "hire" | "hires" | "buy" | "buys" | "bought"), Some(k)) = (v.as_deref(), behind.iter().position(|w| matches!(*w, "for" | "at"))) {
                    let what = behind.drain(..k).collect::<Vec<_>>();
                    if !self.who(&what) { return None }
                }
                if !self.who(&who) || !behind.iter().all(|w| small(&w.to_string())) || !mid.iter().all(|w| small(w) || is(VERBS, w)) || !right.iter().all(|w| small(w) || is(HOLDERS, w)) { return None }
                let (mut a, mut b) = (amount(i)?, amount(j)?);
                let cost = v.as_deref().is_some_and(|v| is("cost costs paid pay pays charge charges earn earns save saves", v));
                // "Eggs cost 2.40 for 10": ten of them
                if cost && b.kind == Kind::Bare && who.len() == 1 && who[0].ends_with('s') && mid.iter().any(|w| w == "for") { b.kind = Kind::Thing(one(who[0]).into()) }
                // "and works 38 hours a week": so much of each week counts
                if a.is("s") && b.is("s") && b.n == Rat::from(1) && a.over(&b)? < Rat::from(1) && !self.rates.is_empty() && self.shift.is_none() && v.as_deref().is_some_and(|v| is("works worked work runs ran is", v)) {
                    self.shift = Some((a, b));
                    return Some(());
                }
                // The charge of a battery goes by the same part of the whole. Other per cents are taken of what is left
                let charge = c.iter().any(|t| is("battery phone laptop tablet", t.word()));
                // At a higher speed the same way takes less time
                if [&a, &b].iter().any(|x| x.kind == Kind::Bare) && [&a, &b].iter().any(|x| x.is("s")) && c.iter().any(|t| is("speed pace", t.word())) { return None }
                if a.kind == b.kind || a.n.is_zero() || b.n.is_zero() || b.unit == "%" || a.unit == "%" && !charge { return None }
                // Two numbers of people and days are no rate: more of them need less time
                let takes = mid.is_empty() && v.as_deref().is_some_and(|v| is("take takes took", v));
                if matches!(&a.kind, Kind::Thing(_)) && b.is("s") && (m.is_some() || takes) { return None }
                for x in [&mut a, &mut b] { if cost && x.kind == Kind::Bare { x.kind = Kind::Money(String::new()) } }
                if a.kind == Kind::Bare && b.kind == Kind::Bare { return None }
                // "A baby weighs 4 kg at 1 month" is what it is at that time, and no rate
                if b.is("s") && mid.iter().any(|w| matches!(&**w, "at" | "after" | "with")) && v.as_deref().is_some_and(|v| is("weigh weighs weighed measure measures measured", v)) || v.is_none() && c.iter().any(|t| is("tall heavy", t.word())) { return None }
                let way = |l: &str| v.as_deref().is_some_and(|v| is(l, v));
                // "It gets 1.5 cm shorter every hour": it gets, and yet it is less
                let less = mid.iter().chain(&right).chain([&a.what, &b.what]).any(|w| is("shorter lower thinner smaller lighter narrower colder cooler shallower cheaper less fewer younger", w));
                if less && !way(UP) { return None }
                self.rates.push(Rate { a, b, up: way(UP) && !less, down: way(DOWN) || less });
                Some(())
            }
            [i] => {
                let (left, right) = (words(&c[..i]), words(&c[i + 1..]));
                if let Some(k) = left.iter().position(|w| is("works worked work drives drove walks walked runs ran stays stayed buys bought parks parked rides rode needs wants", w)).filter(|_| self.given.is_none() && !self.rates.is_empty()) {
                    let who: Vec<&str> = left[..k].iter().map(String::as_str).collect();
                    let quiet = |w: &String| is(FILL, w) || is("monday tuesday wednesday thursday friday saturday sunday today yesterday tomorrow", w);
                    if !self.who(&who) || !left[k + 1..].iter().chain(&right).all(quiet) { return None }
                    self.given = Some(amount(i)?);
                    return Some(());
                }
                // "A roof tile weighs 3.2 kg": what goes for one of them
                if let ([Tok::Word(e), ..], Some(k)) = (c, left.iter().rposition(|w| is("weighs costs covers needs uses requires carries", w)).filter(|k| *k > 1)) {
                    let who: Vec<&str> = left[1..k].iter().map(String::as_str).collect();
                    if matches!(&**e, "a" | "an" | "each" | "every" | "one") && !who.is_empty() && k + 1 == left.len() && right.iter().all(|w| w == "each") && self.rates.is_empty() && self.who(&who) {
                        let cost = left[k] == "costs";
                        let a = amount(i)?;
                        let a = if cost && a.kind == Kind::Bare { Amount { kind: Kind::Money(String::new()), ..a } } else { a };
                        if a.kind == Kind::Bare || a.unit == "%" { return None }
                        self.rates.push(Rate { a, b: Amount { n: Rat::from(1), kind: Kind::Thing(one(who[who.len() - 1]).into()), unit: String::new(), what: String::new() }, up: false, down: false });
                        return Some(());
                    }
                }
                let k = left.iter().position(|w| is(LEVEL, w))?;
                let who: Vec<&str> = left[..k].iter().map(String::as_str).collect();
                let a = amount(i)?;
                let holds = left[k..].iter().any(|w| matches!(&**w, "holds" | "hold" | "contains"));
                if self.level.is_some() || !self.who(&who) || !left[k..].iter().all(|w| is(LEVEL, w) || is("a an the capacity volume", w)) { return None }
                if !right.iter().all(|w| is(SHAPES, w) && w != "old" || is("now today of and it he she", w)) { return None }
                self.level = Some((a, holds));
                Some(())
            }
            _ => None,
        }
    }
    fn tell(&self, c: &[Tok]) -> Option<Heard> {
        let mut s = self.clone();
        if s.clause(c).is_some() { return Some(s) }
        (1..c.len()).filter(|k| matches!(c[*k].word(), "and" | "," | "but" | "while")).find_map(|k| self.tell(&c[..k])?.tell(&c[k + 1..]))
    }
}
fn same(a: &Amount, b: &Amount) -> bool {
    let what = a.what.is_empty() || b.what.is_empty() || a.what == b.what;
    what && match (&a.kind, &b.kind) { (Kind::Money(x), Kind::Money(y)) => x == y || x.is_empty() || y.is_empty(), (Kind::Money(_), Kind::Bare) | (Kind::Bare, Kind::Money(_)) => true, (x, y) => x == y }
}
/// Hours in days and days in years, with what was taken for granted
fn spans(c: &mut Amount, b: &Amount, notes: &mut Vec<String>) -> Option<()> {
    // A month is no unit, as it has no fixed length
    let month = |a: &Amount| a.kind == Kind::Thing("month".into());
    if month(c) && b.is("s") {
        *c = Amount { n: c.n.clone() * Rat::from(30), kind: Kind::Of(unit::made("s")), unit: "days".into(), what: String::new() };
        notes.push("A month was counted as 30 days".into());
    } else if month(b) && c.is("s") && matches!(&*c.unit, "year" | "years") {
        *c = Amount { n: c.n.clone() * Rat::from(12), ..b.clone() };
    }
    if !c.is("s") || !b.is("s") { return Some(()) }
    let rank = |u: &str| match u.trim_end_matches('s') { "year" | "yr" => 5, "week" => 3, "day" | "d" => 2, _ => 1 };
    let (x, y) = (rank(&c.unit), rank(&b.unit));
    if x > 3 && y < 4 {
        c.n = c.n.clone() * Rat::from(365);
        c.unit = "days".into();
        notes.push("A year was counted as 365 days".into());
    }
    if y > 3 && x < 4 { return None }
    if x > 1 && y == 1 { notes.push("A day was taken as 24 hours without a break".into()) }
    Some(())
}
#[derive(PartialEq, Debug)]
enum Wants {
    Time,
    Length,
    Money,
    /// How tall, how long after a while: what the thing measures then
    Level,
    /// A name or a unit, or nothing
    Much(String),
    /// Kilometres in one hour, in this unit
    Rate(String),
}
/// The question with what the sentences told
fn asked(h: &Heard, q: &[Tok], raw: &str) -> Option<Pair> {
    // What a rate is worth in another unit, "What is his speed in m/s?": the hour of km/h is no amount
    let to = raw.rsplit_once(" in ").map(|x| x.1.trim().trim_end_matches(['?', '.', ' ']).replace("ml per hour", "ml/hour")).filter(|u| unit::unit(u).is_some());
    let per = |u: &str| h.rates.first().is_some_and(|r| unit::unit(u).zip(unit::unit(&format!("({})/({})", r.a.unit, r.b.unit))).is_some_and(|(x, y)| x.dim == y.dim));
    let to = to.filter(|u| per(u));
    let q = if let Some(k) = q.iter().rposition(|t| t.word() == "in").filter(|_| to.is_some()) { &q[..k] } else { q };
    let mut notes: Vec<String> = vec![];
    let w: Vec<&str> = q.iter().map(Tok::word).collect();
    let has = |l: &str| w.iter().any(|x| is(l, x));
    let mut c: Vec<&Amount> = q.iter().filter_map(Tok::amount).collect();
    // "How long until it goes from 20 to 80 percent"
    let way;
    if let ([a, b], Some(k)) = (&c[..], w.iter().position(|x| *x == "from")) {
        if w.get(k + 2) != Some(&"to") || h.level.is_some() { return None }
        let (a, b) = (if a.kind == Kind::Bare { Amount { n: a.n.clone(), ..(*b).clone() } } else { (*a).clone() }, *b);
        let n = b.n.clone() - a.n.clone() * a.over(&Amount { n: Rat::from(1), ..b.clone() })? / a.n.clone();
        if n <= Rat::from(0) || h.rates.iter().any(|r| r.down) { return None }
        way = Amount { n, ..b.clone() };
        c = vec![&way];
    }
    if let Some(g) = &h.given {
        if !c.is_empty() { return None }
        c.push(g);
    }
    let start = w.iter().position(|x| is("how what when", x))?;
    let r = match &h.rates[..] {
        // 18 euros per hour and 38 hours a week are 684 euros a week
        [r] => match &h.shift {
            Some((a, b)) => {
                notes.push(format!("{} {} in each {} were counted", a.number(), a.unit, b.unit));
                Rate { a: Amount { n: r.a.n.clone() * a.over(&r.b)?, ..r.a.clone() }, b: b.clone(), ..r.clone() }
            }
            None => r.clone(),
        },
        // What runs in less what runs out
        [x, y] if (x.up && y.down || x.down && y.up) && same(&x.a, &y.a) && x.a.unit == y.a.unit && x.b == y.b => {
            let n = if x.up { x.a.n.clone() - y.a.n.clone() } else { y.a.n.clone() - x.a.n.clone() };
            if n.is_zero() { return None }
            let up = n > Rat::from(0);
            notes.push("What goes out was taken off what comes in".into());
            Rate { a: Amount { n: if up { n } else { Rat::from(0) - n }, ..x.a.clone() }, b: x.b.clone(), up, down: !up }
        }
        _ => return None,
    };
    let (head, mut rest) = (&w[start..], start + 2);
    let wants = match head {
        ["how", "long", ..] if h.level.as_ref().is_some_and(|l| l.0.is("m") && (has("left after still") || c.first().is_some_and(|c| c.is("s")))) => Wants::Level,
        ["how", "long", ..] | ["when", ..] => { if head[0] == "when" { rest = start + 1 } Wants::Time }
        ["how", "far", ..] => Wants::Length,
        ["how", "tall" | "high" | "deep" | "thick" | "wide" | "heavy", ..] => Wants::Level,
        ["how", "fast", ..] if c.is_empty() => Wants::Rate(to.clone()?),
        ["what", "is" | "was", ..] if c.is_empty() && to.is_some() => Wants::Rate(to.clone()?),
        ["how", "much" | "many", x, ..] if !is(FILL, x) && !is(VERBS, x) && !x.is_empty() && !is("left after more", x) => { rest += 1; Wants::Much(x.to_string()) }
        ["how", "much" | "many", ..] => if has("cost costs paid pay charge price") { Wants::Money } else { Wants::Much(String::new()) },
        ["what", "is" | "do" | "does" | "will" | "would", ..] if has("cost costs paid pay price earn") => Wants::Money,
        _ => return None,
    };
    if let Wants::Rate(u) = wants {
        let ok = h.level.is_none() && w[start..].iter().all(|x| is(FILL, x) || is(VERBS, x) || is("fast what how speed rate", x) || h.names.iter().any(|n| n == one(x)));
        return ok.then(|| (format!("{} / ({}) in {u}", r.a.show(), r.b.show()), Some("The mean over all of it".into())));
    }
    // Words that nobody knows would change the meaning
    let ends = "reach reaches top end arrive car bike train bus truck motorbike left done through from to goes remaining remain remains still after empty gone out over burnt burned used up down finished finish full last dry melted";
    let known = |k: usize| {
        let x = w[k];
        let bought = k > 1 && matches!(w[k - 1], "a" | "an" | "the") && matches!(w[k - 2], "buy" | "afford" | "get");
        x.is_empty() || matches!(x, "," | "takes" | "during" | "within" | "until" | "till" | "before" | "it'll" | "afford") || is(FILL, x) || is(VERBS, x) || is(HOLDERS, x) || is(ends, x) || is(SHAPES, x) && wants == Wants::Level || h.names.iter().any(|n| n == one(x)) || [&r.a, &r.b].iter().any(|a| a.what == one(x) || a.kind == Kind::Thing(one(x).into())) || bought
    };
    if !(0..start).all(known) || !(rest.min(w.len())..w.len()).all(known) { return None }
    let good = |a: &Amount| match &wants {
        Wants::Time => a.is("s") || a.kind == Kind::Thing("month".into()),
        Wants::Length => a.is("m"),
        Wants::Money => matches!(a.kind, Kind::Money(_)),
        Wants::Much(x) if x.is_empty() => !a.is("s") && !(has("many") && matches!(a.kind, Kind::Money(_))),
        Wants::Much(x) if x == "money" => matches!(a.kind, Kind::Money(_)),
        // "It drips 3 times": how many drips
        Wants::Much(x) => a.is(x) || a.kind == Kind::Thing(one(x).into()) || a.what == one(x) || matches!(a.kind, Kind::Thing(ref t) if t == "time") && is(VERBS, x) || a.what.is_empty() && matches!(a.kind, Kind::Of(_)) && !a.is("s") && !a.is("m") && is("water petrol fuel gas diesel electricity juice milk oil", x) || matches!(a.kind, Kind::Money(_)) && matches!(&**x, "euros" | "dollars" | "pounds"),
        Wants::Level | Wants::Rate(_) => false,
    };
    let into = |a: &Amount| if let Wants::Much(x) = &wants { if a.is(x) && one(x) != one(&a.unit) { format!(" in {x}") } else { String::new() } } else { String::new() };
    // So many times of an amount: units cancel by themselves, and money knows none
    let times = |a: &Amount, c: &Amount, b: &Amount| -> Option<String> {
        Some(match a.kind {
            Kind::Money(ref m) => { let k = c.over(b)?; if m.is_empty() { format!("{} * {}", a.number(), Amount { n: k, ..c.clone() }.number()) } else { format!("{} {m} * {}", a.number(), Amount { n: k, ..c.clone() }.number()) } }
            // No calculation has months in it, because they are not equally long
            Kind::Thing(ref t) if t == "month" => format!("Quantity[{}, \"months\"]", Amount { n: c.over(b)? * a.n.clone(), ..a.clone() }.number()),
            _ if b.n == Rat::from(1) && !matches!(c.kind, Kind::Of(_)) => format!("{} * {}", a.show(), c.show()),
            _ => format!("{} * ({}) / ({})", a.show(), c.show(), b.show()),
        })
    };
    let mut whole = |a: &Amount, n: Option<Rat>| if matches!(a.kind, Kind::Thing(_)) && n.is_some_and(|n| !n.is_int()) { notes.push("What is counted comes in whole numbers, and this is not one: round it as it makes sense".into()) };
    let (query, mut said) = match (&h.level, &c[..]) {
        (None, [c]) => {
            let mut c = (*c).clone();
            // "3 pizzas for 8 people, how many for 20"
            if let Some(x) = [&r.a, &r.b].into_iter().find(|x| matches!(x.kind, Kind::Thing(_))).filter(|_| c.kind == Kind::Bare) { c.kind = x.kind.clone() }
            let mut more = vec![];
            if let Some(y) = [&r.a, &r.b].into_iter().find(|y| y.is("s") || y.kind == Kind::Thing("month".into())) { spans(&mut c, y, &mut more)? }
            let (x, y) = if same(&c, &r.b) && !same(&c, &r.a) { (&r.a, &r.b) } else if same(&c, &r.a) { (&r.b, &r.a) } else { return None };
            // "A bag lasts 4 people 6 days. How long does it last 3 people": fewer of them need longer, and not less long
            if wants == Wants::Time && q.iter().position(|t| t.amount().is_some()).is_some_and(|k| w[..k].iter().rev().find(|x| **x != "for").is_some_and(|x| is("last lasts enough", x))) && matches!(y.kind, Kind::Thing(_)) { return None }
            if [&c, y].iter().any(|a| a.is("m") && !a.what.is_empty() && !is(LONG, &a.what)) { return None }
            if !good(x) || has("left remaining remain remains still after") && !(has("after") && (!r.down || has("leaked lost burned burnt used dripped evaporated drunk eaten melted drained fallen shrunk") && !has("left remaining remain remains still"))) { return None }
            // Where something went before, the question may be what is left
            whole(x, c.over(y).map(|k| k * x.n.clone()));
            (times(x, &c, y)? + &into(x), more)
        }
        (Some((l, _)), [c]) => {
            let mut l = l.clone();
            if l.kind == Kind::Bare && matches!(r.a.kind, Kind::Money(_)) { l.kind = r.a.kind.clone() }
            if !same(&l, &r.a) || r.up == r.down { return None }
            let mut c = (*c).clone();
            let mut more = vec![];
            if same(&c, &r.b) && c.is("s") || c.kind == Kind::Thing("month".into()) || r.b.kind == Kind::Thing("month".into()) && c.is("s") {
                spans(&mut c, &r.b, &mut more)?;
                if !same(&c, &r.b) { return None }
                let level = matches!(wants, Wants::Level) || matches!(&wants, Wants::Much(x) if (has("left remaining still after now in there") || x == "left") && !has("lose loses burn used grow gain") && (x.is_empty() || good(&r.a)));
                let far = c.over(&r.b)? * r.a.over(&l)?;
                if !level || r.down && far > Rat::from(1) { return None }
                let sign = if r.up { "+" } else { "-" };
                let long = match l.kind { Kind::Money(ref m) => format!("{} {m}", l.number()).trim_end().to_string(), _ => l.show() };
                (format!("{long} {sign} {}", times(&r.a, &c, &r.b)?), more)
            } else if same(&c, &l) && wants == Wants::Time {
                // Until it has grown or burnt down to so much
                let far = c.over(&l)?;
                if (far > Rat::from(1)) != r.up || far == Rat::from(1) { return None }
                let (x, y) = if r.up { (&c, &l) } else { (&l, &c) };
                (format!("({} - {}) / ({} / ({}))", x.show(), y.show(), r.a.show(), r.b.show()), more)
            } else { return None }
        }
        (Some((l, holds)), []) => {
            // "I walk 80 m per minute. How long for a street of 1.2 km", "a hose delivers 25 litres a minute, how long to fill the pool"
            let way = l.is("m") && !r.up && !r.down && has("walk walks drive drives go run ride cycle cross travel get swim sail");
            let gone = way || l.is("m") && r.up && has("reach") || *holds && (has("fill") && !r.down || has("empty") && !r.up) || r.down && has("empty gone out over burnt burned used last lasts finished melted dry") || !r.up && !r.down && has("done finished through") || r.up && *holds && has("full");
            let time = wants == Wants::Time || matches!(&wants, Wants::Much(x) if r.b.is(x));
            if !same(l, &r.a) || !gone || !time { return None }
            (format!("{}{}", times(&r.b, l, &r.a)?, if let Wants::Much(x) = &wants { format!(" in {x}") } else { String::new() }), vec![])
        }
        _ => return None,
    };
    said.extend(notes);
    said.insert(0, "The same rate was taken all the time".into());
    // Per cents of a charge are as many as they are
    let query = query.replace(" %)", ")").replace("% *", "*");
    Some((query, Some(said.join(". "))))
}
/// The sentences before the question, and the question. "5 km in 25 minutes, how long for 8 miles" is both in one.
pub(crate) fn split(t: &str) -> Option<(Vec<String>, String)> {
    let mut v: Vec<String> = vec![];
    let mut from = 0;
    let b = t.as_bytes();
    for k in 0..b.len() {
        if matches!(b[k], b'.' | b'?' | b'!' | b';' | b'\n') && b.get(k + 1).is_none_or(|c| c.is_ascii_whitespace()) {
            v.push(t[from..k].trim().into());
            from = k + 1;
        }
    }
    v.push(t[from..].trim().into());
    v.retain(|s| !s.is_empty());
    let q = v.pop()?;
    let low = q.to_lowercase();
    let at = ["how", "what", "when", "which", "by what", "in how", "by how"].iter().filter_map(|w| low.match_indices(w).find(|(k, _)| (*k == 0 || low.as_bytes()[k - 1] == b' ') && low[k + w.len()..].starts_with([' ', '\''])).map(|x| x.0)).min()?;
    // "For 8 miles, how long" keeps its amount with the question where a sentence stands before it
    if at > 0 && q.is_char_boundary(at) && (v.is_empty() || !low[..at].starts_with(['f', 'i', 'a'])) {
        v.push(q[..at].trim().trim_end_matches(',').into());
        return Some((v, q[at..].into()));
    }
    Some((v, q))
}
pub(crate) fn money(t: &str) -> bool {
    crate::words::has_word(t, &["cost", "costs", "pay", "pays", "price", "earn", "earns", "charge", "charges", "save", "saves", "buy", "sell", "sells", "rent", "salary"])
}
pub fn read(t: &str) -> Option<Pair> {
    // "petrol 1.79 a litre, 38 litres": what is asked is only named
    if let Some(c) = crate::words::fits(t, "(the) * # a|per|an litre|liter|kg|kilo|kilogram|metre|meter|hour|day|night|pound|gallon|piece (,) (for) #").first().filter(|c| c[0].split(' ').count() < 4 && c[1].split(' ').count() < 3 && c[2].starts_with(|c: char| c.is_ascii_digit())) {
        let of = ["a", "per", "an"].iter().find_map(|w| t.split_once(&format!(" {w} "))).map(|x| x.1.split([' ', ',']).next().unwrap_or(""))?;
        return story(&format!("{} costs {} per {of}. How much do {} cost?", c[0], c[1], c[2]));
    }
    story(t)
}
/// "Burns 2 cm per hour, how long is it after 30 minutes": what is missing is how long it was
pub fn unbegun(t: &str) -> Option<String> {
    let t = digits(t);
    let (told, q) = split(&t)?;
    let h = told.iter().try_fold(Heard::default(), |h, s| h.tell(&tokens(s, false)))?;
    let q = tokens(&q, false);
    let w: Vec<&str> = q.iter().map(Tok::word).collect();
    let ([r], None, Some(c)) = (&h.rates[..], &h.level, q.iter().find_map(Tok::amount)) else { return None };
    let thing = r.a.is("m") || r.a.is("kg") || r.a.is("m^3");
    let size = matches!(w[..], ["how", "long" | "tall" | "high" | "deep" | "thick" | "heavy", "is" | "will", ..]) || w.contains(&"left") && w.starts_with(&["how", "much"]);
    if !thing || !size || !c.is("s") || r.up == r.down { return None }
    let by = Amount { n: r.a.n.clone() * c.over(&r.b)?, ..r.a.clone() };
    if !crate::numbers::finite(&by.n) { return None }
    Some(format!("What it was at the beginning is missing, and without it only the change can be worked out: {} {} in {}. Add the beginning, as in \"It is 20 {} at first\".", by.show(), if r.up { "more" } else { "less" }, c.show(), r.a.unit))
}
fn story(t: &str) -> Option<Pair> {
    if t.len() > 400 || t.contains(['=', '[', '{', '^']) || !t.contains(|c: char| c.is_ascii_digit()) { return None }
    let t = digits(t);
    if t.to_lowercase().split(|c: char| !c.is_alphabetic()).any(|w| is(NO_RATE, w)) { return None }
    let (told, q) = split(&t)?;
    if told.is_empty() || told.len() > 4 { return None }
    let coins = money(&t.to_lowercase());
    let h = told.iter().try_fold(Heard::default(), |h, s| h.tell(&tokens(s, coins)))?;
    asked(&h, &tokens(&q, coins), &q.to_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_rate_and_one_question() {
        let mut wrong = vec![];
        for (q, a) in [
            ("A cyclist covers 5 km in 25 minutes. How long will 8 miles take her?", "25 minutes * (8 miles) / (5 km)"), ("5 km in 25 minutes, how long for 8 miles", "25 minutes * (8 miles) / (5 km)"),
            ("A candle is 24 cm long and burns 2 cm per hour. How long is it after 30 minutes?", "24 cm - 2 cm * (30 minutes) / (1 hour)"), ("A plant is 15 cm tall and grows 4 mm per day. How tall is it after 3 weeks?", "15 cm + 4 mm * (3 weeks) / (1 day)"),
            ("A boat costs 5 euros per hour. How much do 5 hours cost?", "5 euros * 5"), ("a boat costs 5 euros per hour, how much for 5 hours", "5 euros * 5"), ("We rent a boat for 12 euros an hour. How much is it for 90 minutes?", "12 euros * 1.5"),
            ("A printer prints 20 pages per minute. How long does it take for 350 pages?", "1 minute * (350) / (20)"), ("A tap drips 3 times every 5 seconds. How many drips is that in an hour?", "3 * (1 hour) / (5 seconds)"),
            ("A baker makes 240 rolls in 3 hours. How many rolls does he make in 5 hours?", "240 * (5 hours) / (3 hours)"), ("A worker digs 6 m of trench in 4 hours. How many metres does he dig in 7 hours?", "6 m * (7 hours) / (4 hours) in metres"),
            ("Tom saves 15 euros a month. How long until he can buy a bike for 240 euros?", "1 month * (240) / (15)"), ("A pack of 6 eggs costs 2.10. How much does one egg cost?", "2.1 * (1/6)"), ("A pump moves 200 litres per minute. How long does it take to empty a pool of 48000 litres?", "1 minute * (48000 litres) / (200 litres)"),
            ("A runner does 100 m in 12 seconds. What is that in km/h?", "100 m / (12 seconds) in km/h"), ("A teacher corrects 28 tests in 3.5 hours. How long does she need for one test?", "3.5 hours * (1) / (28)"),
            ("A water tank holds 750 litres. A family uses 120 litres per day. How many days does the water last?", "1 day * (750 litres) / (120 litres) in days"), ("Tom has 50 euros and saves 15 a month. How much does he have after 6 months?", "50 euros + 15 * 6"),
            ("Lisa earns 14 euros an hour. She works 6 hours on Saturday. How much does she earn?", "14 euros * 6"), ("A baby drinks 150 ml of milk 5 times a day. How many litres does it drink in a week?", "750 ml * (1 week) / (1 day) in litres"), ("My phone charges 1 percent every 2 minutes. How long until it goes from 20 to 80 percent?", "2 minutes * (60) / (1)"), ("A worker earns 18 euros per hour and works 38 hours a week. What does he earn in 4 weeks?", "684 euros * 4"), ("A 5 litre bucket is filled in 40 seconds. How many litres flow per minute?", "5 litre * (1 minute) / (40 seconds)"), ("A book has 360 pages. I read 24 pages a day. After how many days am I done?", "1 day * (360) / (24) in days"),
            ("two pizzas cost 17 euros, how much are five", "17 euros * 2.5"), ("A roof tile weighs 3.2 kg. How much do 450 tiles weigh?", "3.2 kg * 450"), ("My plant grows 1.5 cm a week. How long until it has grown 12 cm?", "1 week * (12 cm) / (1.5 cm)"),
            ("Eggs cost 2.40 for 10. What do 25 eggs cost?", "2.4 * 2.5"), ("One dollar is worth 0.92 euros. How many euros do I get for 250 dollars?", "0.92 euros * 250"), ("A snail climbs 20 cm per hour. The wall is 3 m high. When does it reach the top?", "1 hour * (3 m) / (20 cm)"), ("We drove 450 km with 36 litres. How much does the car use per 100 km?", "36 litres * (100 km) / (450 km)"),
            ("Every student needs 3 notebooks. How many are needed for 27 students?", "3 * 27"),
            ("A swimming pool holds 60000 litres. A hose delivers 25 litres per minute. How many hours does it take to fill it?", "1 minute * (60000 litres) / (25 litres) in hours"), ("Our street is 1.2 km long. I walk 80 m per minute. How long does it take me to walk down the street?", "1 minute * (1.2 km) / (80 m)"), ("A water bottle leaks 15 ml every 10 minutes. How much has leaked out after 2 hours?", "15 ml * (2 hours) / (10 minutes)"),
            ("A cable weighs 0.25 kg per metre. How much do 60 m weigh?", "0.25 kg * (60 m) / (1 metre)"), ("A tank holds 500 litres. It fills with 20 litres per minute and loses 5 litres per minute. When is it full?", "1 minute * (500 litres) / (15 litres)"),
        ] {
            if read(q).map(|x| x.0).as_deref() != Some(a) { wrong.push(format!("{q}: {:?}, not {a}", read(q).map(|x| x.0))) }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
    #[test]
    fn a_story_without_its_beginning() {
        assert!(unbegun("burns 2 cm per hour, how long is it after 30 minutes").is_some_and(|m| m.contains("1 cm less in 30 minutes")));
        assert_eq!(unbegun("A car drives 150 km in 2 hours. How long for 225 km?"), None);
    }
    /// A word that changes the meaning, a number too many, a question about something else, and what does not go in step
    #[test]
    fn not_these() {
        let mut wrong = vec![];
        for q in [
            "A car drives 150 km in 2 hours. How long does it need for 225 km uphill?", "A car drives 150 km in 2 hours with a break of 20 minutes. How long does it need for 225 km?", "3 shirts dry in 2 hours. How long do 6 shirts take?", "3 shirts need 2 hours on the line. How long do 6 shirts need?",
            "A candle burns 2 cm per hour. How long is it after 30 minutes?", "A boat costs 5 euros per hour. How much do 5 litres cost?", "A baker makes 240 rolls in 3 hours. How many cakes does he make in 5 hours?", "A candle is 4 cm long and burns 2 cm per hour. How long is it after 3 hours?",
            "The first hour costs 5 euros and each more 2 euros. What do 4 hours cost?", "A car drives 150 km in 2 hours. How long would a faster car need for 225 km?", "A taxi costs 5 euros and 2 euros per km. How much do 8 km cost?", "A runner does not run 100 m in 12 seconds. What is that in km/h?", "Lisa earns 14 euros an hour. She works 6 hours a day. How much does she earn?", "Paul is 1.80 m tall and weighs 76 kg. What is his bmi?", "Weighs 76 kg. How much do 3 weigh?", "A tile weighs 3.2 kg. How much do 450 bricks weigh?", "Eggs cost 2.40 for 10 in the market of another town. What do 25 eggs cost?", "A value grows 5 percent every year. How long until it goes from 20 to 80 percent?", "A shop sells 30 pens per day except on sundays. How many in 3 weeks?",
        ] {
            if let Some(x) = read(q) { wrong.push(format!("{q}: {x:?}")) }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
}
