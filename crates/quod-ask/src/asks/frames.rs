//! Situations with a few quantities and a question for one of them: a thing is bought and sold, a loan is paid back, a car needs
//! fuel. Whatever two people call these quantities and in whatever order they tell them, the word of the question names the one that
//! is wanted, and no other one is ever the answer.
//!
//! A situation is a file in `data/asks`. Its lines:
//!
//! | line | |
//! |---|---|
//! | `frame Buying and selling` | the name on the page |
//! | `key margin markup` | without one of these words the file is not looked at |
//! | `q cost money the price paid` | a quantity: its name in formulas, its kind, and what people read |
//! | `rule margin = (price - cost)/price` | a formula. The quantity in front of it is known as soon as those behind it are |
//! | `unless n = 1 \| Interest is added once a year` | a value that holds if nobody says another one, and the sentence about it |
//! | `check price > 0 \| why not` | a condition, for a value that is given or worked out |
//! | `else before after` | what is worked out if the text asks for nothing by name: the first of these that is not told |
//! | `note margin \| sentence` | what the page says beside an answer |
//! | `in gallons fuel mpg` | the unit of a quantity if an amount was given in the last one |
//! | `tell bought [<thing>] (for\|at) {cost}` | how people give a quantity |
//! | `ask margin: [profit] margin` | how they ask for it |
//! | `= sentence \| answer` | an example; `! sentence` is one that this file must leave |
//!
//! In a pattern `(a|b c)` is one of several, `[a]` may be missing, `{cost}` is a value of that quantity, `<thing>` up to three words
//! that name what it is about, `{fuel:unit}` a unit in which the answer is wanted. ` => factor = 2` behind it gives values that the words
//! imply. Every word of a text has to have its place, every number has to be used, and where two ways of reading it end in different
//! answers there is none.
use crate::found::{neat, short, Found};
use crate::page::*;
use quod_area::unit;
use quod_engine::numeric;
use quod_expr::{Expr, Node};
use quod_life::num;
use quod_num::Rat;
use std::collections::BTreeMap;
use std::sync::OnceLock;

const FILES: &[&str] = &[
    include_str!("../../data/asks/trade.txt"),
    include_str!("../../data/asks/saving.txt"),
    include_str!("../../data/asks/paint.txt"),
    include_str!("../../data/asks/change.txt"),
    include_str!("../../data/asks/growth.txt"),
    include_str!("../../data/asks/loan.txt"),
    include_str!("../../data/asks/fuel.txt"),
    include_str!("../../data/asks/even.txt"),
    include_str!("../../data/asks/shadow.txt"),
];

// ---------- the files ----------
#[derive(Clone, Debug, PartialEq)]
enum Kind {
    Money,
    Percent,
    /// Measured in years
    Time,
    Count,
    Number,
    /// Measured in this unit
    Of(String),
}
#[derive(Debug)]
struct Quantity {
    name: String,
    kind: Kind,
    say: String,
}
#[derive(Debug)]
enum Part {
    Word(String),
    Slot(usize),
    Thing,
    /// A unit for the answer
    Unit(usize),
    Any(Vec<Vec<Part>>),
}
#[derive(Debug)]
struct Turn {
    /// The quantity that is asked for, and whether the answer is wanted in percent
    asks: Option<usize>,
    parts: Vec<Part>,
    sets: Vec<(usize, Rat)>,
}
#[derive(Debug)]
struct Rule {
    to: usize,
    text: String,
    formula: Expr,
    needs: Vec<usize>,
}
#[derive(Debug, Default)]
pub(crate) struct Frame {
    title: String,
    keys: Vec<String>,
    all: Vec<Quantity>,
    rules: Vec<Rule>,
    unless: Vec<(usize, Rat, String)>,
    checks: Vec<(Expr, String)>,
    notes: Vec<(usize, String)>,
    units: Vec<(String, usize, String)>,
    /// What is worked out if nothing is asked for: the first of these that the numbers give
    other: Vec<usize>,
    turns: Vec<Turn>,
    #[cfg(test)]
    examples: Vec<(String, String)>,
    #[cfg(test)]
    not: Vec<String>,
}
fn words(t: &str) -> Vec<String> {
    let mut v = vec![String::new()];
    let mut inside = false;
    for c in t.chars() {
        inside = match c { '{' | '<' => true, '}' | '>' => false, _ => inside };
        match c {
            '(' | ')' | '[' | ']' | '|' if !inside => v.extend([c.to_string(), String::new()]),
            ' ' if !inside => v.push(String::new()),
            c => if let Some(w) = v.last_mut() { w.push(c) },
        }
    }
    v.retain(|w| !w.is_empty());
    v
}
impl Frame {
    fn named(&self, n: &str) -> usize {
        self.all.iter().position(|q| q.name == n).unwrap_or_else(|| panic!("{}: there is no quantity {n}", self.title))
    }
    fn parts(&self, w: &[String], k: &mut usize) -> Vec<Part> {
        let mut v = vec![];
        while *k < w.len() {
            let x = &w[*k];
            match x.as_str() {
                "|" | ")" | "]" => return v,
                "(" | "[" => {
                    let mut all = vec![];
                    if x == "[" { all.push(vec![]) }
                    loop {
                        *k += 1;
                        all.push(self.parts(w, k));
                        if w.get(*k).is_none_or(|x| x != "|") { break }
                    }
                    assert!(*k < w.len(), "{}: a bracket is open in {w:?}", self.title);
                    v.push(Part::Any(all));
                }
                "<thing>" => v.push(Part::Thing),
                x if x.starts_with('{') => {
                    let n = x.trim_matches(['{', '}']);
                    v.push(match n.strip_suffix(":unit") { Some(n) => Part::Unit(self.named(n)), None => Part::Slot(self.named(n)) });
                }
                x => v.push(Part::Word(x.into())),
            }
            *k += 1;
        }
        v
    }
    fn turn(&self, asks: Option<usize>, t: &str) -> Turn {
        let (t, sets) = t.split_once(" => ").unwrap_or((t, ""));
        let sets = sets.split(',').filter(|s| !s.trim().is_empty()).map(|s| { let (n, v) = s.split_once('=').expect("a value"); (self.named(n.trim()), Rat::parse(v.trim()).expect("a number")) }).collect();
        Turn { asks, parts: self.parts(&words(t), &mut 0), sets }
    }
    fn read(text: &str) -> Frame {
        let mut f = Frame::default();
        for l in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
            let (head, rest) = l.split_once(' ').expect("a word and what it is about");
            let pair = |t: &str| { let (a, b) = t.split_once(" | ").expect("a sentence behind the line"); (a.trim().to_string(), b.trim().to_string()) };
            match head {
                "frame" => f.title = rest.into(),
                "key" => f.keys.extend(rest.split(' ').map(String::from)),
                "q" => {
                    let (name, r) = rest.split_once(' ').expect("a kind");
                    let (kind, say) = r.split_once(' ').expect("a name");
                    let kind = match kind { "money" => Kind::Money, "percent" => Kind::Percent, "time" => Kind::Time, "count" => Kind::Count, "number" => Kind::Number, u => Kind::Of(u.trim_start_matches("in:").into()) };
                    f.all.push(Quantity { name: name.into(), kind, say: say.into() });
                }
                "rule" => {
                    let (to, text) = rest.split_once('=').expect("a formula");
                    let formula = quod_expr::parse(text).expect("a formula of the language");
                    let needs = formula.variables().iter().map(|v| f.named(&v.to_string())).collect();
                    f.rules.push(Rule { to: f.named(to.trim()), text: text.trim().into(), formula, needs });
                }
                "unless" => { let (a, say) = pair(rest); let (n, v) = a.split_once('=').expect("a value"); f.unless.push((f.named(n.trim()), Rat::parse(v.trim()).expect("a number"), say)) }
                "check" => { let (a, say) = pair(rest); f.checks.push((quod_expr::parse(&a).expect("a condition"), say)) }
                "note" => { let (a, say) = pair(rest); f.notes.push((f.named(&a), say)) }
                "in" => { let (r, given) = rest.rsplit_once(' ').expect("a unit"); let (u, q) = r.rsplit_once(' ').expect("a quantity"); f.units.push((u.into(), f.named(q), given.into())) }
                "else" => f.other = rest.split(' ').map(|n| f.named(n)).collect(),
                "tell" => { let t = f.turn(None, rest); f.turns.push(t) }
                "ask" => { let (n, p) = rest.split_once(": ").expect("how it is asked"); let t = f.turn(Some(f.named(n)), p); f.turns.push(t) }
                #[cfg(test)]
                "=" => f.examples.push(pair(rest)),
                #[cfg(test)]
                "!" => f.not.push(rest.into()),
                #[cfg(not(test))]
                "=" | "!" => {}
                x => panic!("{x} is no line of data/asks"),
            }
        }
        f
    }
}
/// The files whose words occur. Each is read when it is needed for the first time.
fn frames(t: &[Token]) -> impl Iterator<Item = &'static Frame> + '_ {
    static ALL: OnceLock<Vec<(Vec<&'static str>, OnceLock<Frame>)>> = OnceLock::new();
    let all = ALL.get_or_init(|| FILES.iter().map(|f| (f.lines().filter_map(|l| l.strip_prefix("key ")).flat_map(|l| l.split(' ')).collect(), OnceLock::new())).collect());
    all.iter().enumerate().filter(|(_, (keys, _))| t.iter().any(|x| keys.contains(&x.word.as_str()) || matches!(&x.value, Some((_, Unit::Of(u))) if keys.contains(&u.as_str())))).map(|(k, (_, f))| f.get_or_init(|| Frame::read(FILES[k])))
}

// ---------- the text ----------
#[derive(Clone, Debug, PartialEq)]
enum Unit {
    None,
    Coin(char),
    Percent,
    /// Measured in years
    Years,
    Of(String),
}
#[derive(Clone, Debug)]
struct Token {
    word: String,
    value: Option<(Rat, Unit)>,
}
const COINS: &[(&str, char)] = &[("euro", '€'), ("euros", '€'), ("eur", '€'), ("€", '€'), ("dollar", '$'), ("dollars", '$'), ("usd", '$'), ("$", '$'), ("bucks", '$'), ("pound", '£'), ("pounds", '£'), ("gbp", '£'), ("£", '£')];
/// What a car needs is told in two ways, and one is the other turned upside down: so many litres for 100 km at 1 of it.
fn economy(u: &str) -> Option<Rat> {
    let (gal, uk, mile) = (Rat::frac(3_785_411_784, 1_000_000_000), Rat::frac(454_609, 100_000), Rat::frac(1_609_344, 1_000_000));
    let hundred = Rat::from(100);
    Some(match u { "mpg" | "mpg-us" => &hundred * &gal / mile, "mpg-uk" => &hundred * &uk / mile, "km/l" => hundred, _ => return None })
}
fn open(u: &str) -> bool { matches!(u, "mpg" | "gallon" | "gallons" | "gal") }
/// The names of a unit that say the same, so that each is one word.
const SPELLED: &[(&str, &str)] = &[
    ("miles per us gallon", "mpg-us"), ("miles per uk gallon", "mpg-uk"), ("miles per imperial gallon", "mpg-uk"), ("miles per gallon", "mpg"), ("miles to the gallon", "mpg"), ("miles a gallon", "mpg"), ("us mpg", "mpg-us"), ("uk mpg", "mpg-uk"), ("imperial mpg", "mpg-uk"), ("mpg us", "mpg-us"), ("mpg uk", "mpg-uk"), ("mpg imperial", "mpg-uk"), ("mpg (us)", "mpg-us"), ("mpg (uk)", "mpg-uk"),
    ("kilometers per liter", "km/l"), ("kilometres per litre", "km/l"), ("km per litre", "km/l"), ("km per liter", "km/l"), ("km per l", "km/l"), ("km/litre", "km/l"), ("km/liter", "km/l"),
    ("litres per 100 kilometres", "l/100km"), ("liters per 100 kilometers", "l/100km"), ("litres per 100 km", "l/100km"), ("liters per 100 km", "l/100km"), ("litres per 100km", "l/100km"), ("liters per 100km", "l/100km"), ("litres for 100 km", "l/100km"), ("litres on 100 km", "l/100km"), ("litres every 100 km", "l/100km"), ("litres/100 km", "l/100km"), ("litres/100km", "l/100km"), ("liters/100km", "l/100km"), ("l per 100 km", "l/100km"), ("l per 100km", "l/100km"), ("l/100 km", "l/100km"), ("per cent", "percent"), ("percentage points", "points"),
];
/// Words behind a number that are a unit for some other table and mean nothing of the kind here
const NO_UNIT: &[&str] = &["in", "at", "a", "as", "an", "am", "pm", "to", "on", "is", "per", "each", "times", "day", "cost", "bar", "point", "points"];
fn tokens(text: &str) -> Option<Vec<Token>> {
    let t = text.replace(['\u{2019}'], "'").replace(" p.a.", " a year").replace(" pa ", " a year ");
    let low = t.to_lowercase();
    if low.len() != t.len() && SPELLED.iter().any(|s| low.contains(s.0)) { return None }
    let t = SPELLED.iter().filter(|s| low.contains(s.0)).fold(if low.chars().any(|c| !c.is_ascii()) || low == t { low.clone() } else { t.clone() }, |t, (a, b)| {
        // The words of a unit in any case, and nothing else is touched
        let mut out = String::new();
        let (low, mut from) = (t.to_lowercase(), 0);
        for (k, _) in low.match_indices(a) {
            let whole = !low[k + a.len()..].starts_with(char::is_alphanumeric) && !low[..k].ends_with(char::is_alphabetic);
            if k < from || !whole || low.len() != t.len() { continue }
            out.push_str(&t[from..k]);
            if out.ends_with(|c: char| c.is_ascii_digit()) { out.push(' ') }
            out.push_str(b);
            from = k + a.len();
        }
        out + &t[from..]
    });
    // Numbers, and what stands at them without a space
    let mut raw: Vec<String> = vec![];
    for w in t.split_whitespace() {
        let mut w = w;
        while let Some(r) = w.strip_prefix('(') { w = r }
        let mut tail = vec![];
        while let Some(c) = w.chars().last().filter(|c| matches!(c, ',' | '.' | '?' | '!' | ';' | ':' | ')')) {
            w = &w[..w.len() - c.len_utf8()];
            if c != ')' { tail.push(c.to_string()) }
        }
        let (coin, r) = match w.chars().next() { Some(c @ ('$' | '€' | '£')) => (Some(c), &w[c.len_utf8()..]), _ => (None, w) };
        if r.starts_with(|c: char| c.is_ascii_digit()) {
            let cut = r.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | ',' | '/')) ).unwrap_or(r.len());
            let (n, mut u) = r.split_at(cut);
            // 30x30 and 2026-12-31 are no amounts of this kind
            if u.starts_with('-') && u[1..].starts_with(char::is_alphabetic) { u = &u[1..] }
            if u.starts_with(['-', '^', '*', '+', '=', 'x', '×', ':', '(']) { return None }
            raw.push(n.into());
            if let Some(r) = u.strip_prefix('k').filter(|r| r.is_empty() || r.starts_with(['€', '$', '£'])) { raw.push("thousand".into()); u = r }
            if !u.is_empty() { raw.push(u.into()) }
            if let Some(c) = coin { raw.push(c.to_string()) }
        } else if !w.is_empty() { raw.push(w.into()) }
        tail.reverse();
        raw.extend(tail);
    }
    // "m2" on a keyboard without a small 2
    for w in &mut raw { if let Some((_, b)) = [("m2", "m^2"), ("m²", "m^2"), ("sqm", "m^2"), ("cm2", "cm^2"), ("cm²", "cm^2")].iter().find(|x| x.0 == w.as_str()) { *w = b.to_string() } }
    let mut out: Vec<Token> = vec![];
    let mut k = 0;
    while k < raw.len() {
        let w = raw[k].to_lowercase();
        k += 1;
        if !w.starts_with(|c: char| c.is_ascii_digit()) {
            // A sign of a formula belongs to somebody else
            if w.contains(['=', '*', '+', '^', '[', '{', '"', '<', '>', '\\', '_', '(']) { return None }
            // One is mostly no number: "one of them"
            let n = ["two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"].iter().position(|x| *x == w);
            out.push(Token { word: w, value: n.map(|n| (Rat::from(n as i64 + 2), Unit::None)) });
            continue;
        }
        let Some(mut n) = amount(&w) else { return None };
        for (x, m) in [("thousand", 1_000i64), ("million", 1_000_000), ("billion", 1_000_000_000)] { if raw.get(k).is_some_and(|w| w.eq_ignore_ascii_case(x)) { n = n * Rat::from(m); k += 1 } }
        let next = raw.get(k).map(|w| w.to_lowercase()).unwrap_or_default();
        let mut u = Unit::None;
        if let Some(c) = COINS.iter().find(|c| c.0 == next) { u = Unit::Coin(c.1); k += 1 }
        else if matches!(next.as_str(), "%" | "percent") { u = Unit::Percent; n = n / Rat::from(100); k += 1 }
        else if let Some(per) = match next.as_str() { "years" | "year" | "yrs" | "yr" | "y" => Some(1), "months" | "month" | "mo" => Some(12), "quarters" => Some(4), _ => None } { u = Unit::Years; n = n / Rat::from(per); k += 1 }
        else if economy(&next).is_some() || next == "l/100km" { u = Unit::Of(next); k += 1 }
        else if let Some((j, name)) = (1..=2).rev().find_map(|j| { let x = raw.get(k..k + j)?.join(" "); (raw[k..k + j].iter().all(|w| !NO_UNIT.contains(&w.to_lowercase().as_str())) && unit::unit(&x).is_some()).then_some((j, x)) }) { u = Unit::Of(name); k += j }
        out.push(Token { word: w, value: Some((n, u)) });
    }
    // 4 by 5 by 2.5 m: the unit belongs to each side
    for k in (2..out.len()).rev() {
        let u = match &out[k].value { Some((_, u @ Unit::Of(_))) => u.clone(), _ => continue };
        if matches!(out[k - 1].word.as_str(), "by" | "x" | "×") { if let Some((_, v @ Unit::None)) = &mut out[k - 2].value { *v = u } }
    }
    Some(out)
}
/// 1,200 and 12.50 and 3/4; 1,5 could be two numbers
fn amount(w: &str) -> Option<Rat> {
    if let Some((a, b)) = w.split_once('/') { return Some(Rat::parse(a)? / Rat::parse(b).filter(|b| !b.is_zero())?) }
    if w.contains(',') {
        let mut p = w.split('.').next()?.split(',');
        let first = p.next()?;
        if first.len() > 3 || first.is_empty() || !p.all(|x| x.len() == 3) { return None }
    }
    Rat::parse(&w.replace(',', ""))
}

// ---------- reading ----------
#[derive(Clone, Debug, Default, PartialEq)]
struct Said {
    asks: Option<usize>,
    given: Vec<(usize, Rat)>,
    coin: Option<char>,
    /// A measure as it was typed: 40 mpg, whatever it is reckoned in
    typed: Vec<(usize, String)>,
    unit: Option<String>,
    /// A gallon whose country was not said
    american: bool,
}
const AMERICAN: &str = "A gallon is the one of the United States here. With \"mpg uk\" it is the one of the United Kingdom, which is a fifth larger";
/// Words between two turns, without a meaning of their own
const BETWEEN: &[&str] = &[",", ".", ";", ":", "?", "!", "and", "if", "when", "where", "but", "then", "so", "given", "given that", "with", "suppose", "assume", "assuming", "please", "also", "-"];
const ASKS: &[&str] = &["what is", "what's", "whats", "what are", "what was", "what were", "what will be", "what would be", "what", "which", "find", "calculate", "compute", "work out", "determine", "give me", "tell me", "how much is", "how much was", "how big is", "how large is", "how high is"];
const OWN: &[&str] = &["the", "my", "our", "a", "an", "its", "your", "his", "her", "their", "this", "that", "some"];
/// No name of a thing: whoever says one of these says something about the amounts
const LOUD: &str = "a an the and or if of for at in on to from by with without after before per each every not no but then how what which who when where why is are was were be been do does did have has had can will would tax taxes vat gst fee fees discount interest tip off more less than plus minus times twice half double total all both only other another again sold sell sells selling bought buy buys buying cost costs price prices priced paid pay pays rise rises rose risen fall falls fell fallen grow grows grew grown increase increases increased decrease decreases decreased drop drops dropped up down lost lose gain gained profit loss margin markup percent % rate year years month months monthly yearly annual week weeks day days daily first second last next now today later worth left remaining ago already instead average mean median most least";
fn thing(w: &str) -> bool {
    w.len() > 1 && w.chars().all(|c| c.is_alphabetic() || matches!(c, '-' | '\'')) && !LOUD.split(' ').any(|x| x == w)
}
struct Reader<'a> { f: &'a Frame, t: &'a [Token], work: u32 }
impl Reader<'_> {
    fn phrase(&self, k: usize, p: &str) -> Option<usize> {
        let mut j = k;
        for w in p.split(' ') { if self.t.get(j).is_none_or(|x| x.value.is_some() || x.word != w) { return None } j += 1 }
        Some(j)
    }
    /// The value of a quantity as it is measured, and the coin that it was in
    fn value(&self, q: usize, k: usize) -> Option<(Rat, Option<char>)> {
        let (n, u) = self.t.get(k)?.value.as_ref()?;
        let v = match (&self.f.all[q].kind, u) {
            (Kind::Money, Unit::None) | (Kind::Count | Kind::Number, Unit::None) | (Kind::Percent, Unit::Percent) | (Kind::Time, Unit::Years) => n.clone(),
            (Kind::Money, Unit::Coin(c)) => return Some((n.clone(), Some(*c))),
            (Kind::Of(w), Unit::Of(u)) if w == u => n.clone(),
            (Kind::Of(w), Unit::Of(u)) if w == "l/100km" => economy(u).filter(|_| !n.is_zero())? / n.clone(),
            (Kind::Of(w), Unit::Of(u)) => { let (a, b) = (unit::unit(u)?, unit::unit(w)?); if a.dim != b.dim { return None } n * &(&a.factor / &b.factor) }
            _ => return None,
        };
        Some((v, None))
    }
    fn go(&mut self, parts: &[Part], k: usize, s: &Said, out: &mut Vec<(usize, Said)>) {
        self.work += 1;
        if self.work > 40_000 { return }
        let Some((p, rest)) = parts.split_first() else { out.push((k, s.clone())); return };
        match p {
            Part::Word(w) => if self.t.get(k).is_some_and(|x| x.value.is_none() && x.word == *w) { self.go(rest, k + 1, s, out) },
            Part::Any(all) => for a in all {
                let mut mid = vec![];
                self.go(a, k, s, &mut mid);
                for (j, s) in mid { self.go(rest, j, &s, out) }
            },
            Part::Thing => for n in 1..=3 {
                if !self.t.get(k + n - 1).is_some_and(|x| x.value.is_none() && thing(&x.word)) { break }
                self.go(rest, k + n, s, out);
            },
            Part::Slot(q) => if let Some((v, coin)) = self.value(*q, k) {
                if s.given.iter().any(|g| g.0 == *q) || s.coin.is_some() && coin.is_some() && s.coin != coin { return }
                let mut s = s.clone();
                s.given.push((*q, v));
                if let Some((n, Unit::Of(u))) = &self.t[k].value { s.typed.push((*q, format!("{} {u}", num::show(n)))) }
                s.coin = s.coin.or(coin);
                s.american |= matches!(&self.t[k].value, Some((_, Unit::Of(u))) if open(u));
                self.go(rest, k + 1, &s, out);
            },
            Part::Unit(q) => for n in (1..=2).rev() {
                let Some(name) = self.t.get(k..k + n).filter(|x| x.iter().all(|x| x.value.is_none())).map(|x| x.iter().map(|x| x.word.as_str()).collect::<Vec<_>>().join(" ")) else { continue };
                let Kind::Of(w) = &self.f.all[*q].kind else { return };
                let fits = if w == "l/100km" { name == *w || economy(&name).is_some() } else { unit::unit(&name).zip(unit::unit(w)).is_some_and(|(a, b)| a.dim == b.dim) };
                if fits { let mut s = s.clone(); s.american |= open(&name); s.unit = Some(name); self.go(rest, k + n, &s, out); return }
            },
        }
    }
    /// All ways in which the text from here on falls into turns
    fn all(&mut self, k: usize, s: Said, out: &mut Vec<Said>) {
        if self.work > 40_000 { return }
        if k == self.t.len() { if !out.contains(&s) { out.push(s) } return }
        for b in BETWEEN { if let Some(j) = self.phrase(k, b) { self.all(j, s.clone(), out) } }
        let (f, mut starts) = (self.f, vec![k]);
        for o in OWN { if let Some(j) = self.phrase(k, o) { starts.push(j) } }
        let mut asks = starts.clone();
        for a in ASKS { if let Some(j) = self.phrase(k, a) { asks.push(j); for o in OWN { if let Some(j) = self.phrase(j, o) { asks.push(j) } } } }
        for t in &f.turns {
            if t.asks.is_some() && s.asks.is_some() { continue }
            for j in if t.asks.is_some() { &asks } else { &starts } {
                let mut ends = vec![];
                self.go(&t.parts, *j, &s, &mut ends);
                for (e, mut s) in ends {
                    if e == *j || t.sets.iter().any(|x| s.given.iter().any(|g| g.0 == x.0)) { continue }
                    s.given.extend(t.sets.iter().cloned());
                    s.asks = s.asks.or(t.asks);
                    self.all(e, s, out);
                }
            }
        }
    }
}

// ---------- working out ----------
/// A formula with the values in it: exact, and in fractions as long as they are.
fn worked(f: &Expr, env: &BTreeMap<String, Expr>) -> Option<Expr> {
    fn rat(f: &Expr, env: &BTreeMap<String, Expr>) -> Option<Rat> {
        if let Some(r) = f.as_rat() { return Some(r.clone()) }
        if let Node::Dec(r, _) = f.node() { return Some(r.clone()) }
        if let Some(v) = env.get(&f.to_string()) { return v.as_rat() }
        let a = |k: usize| rat(&f.args()[k], env);
        match f.head_name()? {
            "Plus" => (0..f.args().len()).try_fold(Rat::from(0), |s, k| Some(s + a(k)?)),
            "Times" => (0..f.args().len()).try_fold(Rat::from(1), |s, k| Some(s * a(k)?)),
            "Power" => {
                let (b, e) = (a(0)?, a(1)?);
                let n = e.is_int().then(|| e.to_string().parse::<i64>().ok()).flatten().filter(|n| n.abs() <= 6000)?;
                if b.is_zero() && n <= 0 { return None }
                let mut p = Rat::from(1);
                let (mut q, mut m) = (b, n.unsigned_abs());
                while m > 0 { if m & 1 == 1 { p = &p * &q } q = &q * &q; m >>= 1 }
                Some(if n < 0 { p.recip() } else { p })
            }
            _ => None,
        }
    }
    if let Some(r) = rat(f, env) { return Some(Expr::rat(r)) }
    let e = f.rebuild_with(&|x| env.get(&x.to_string()).cloned(), &mut |x| x);
    let v = neat(&e);
    numeric::real(&v).filter(|x| x.is_finite())?;
    Some(v)
}
struct Shown { text: String, exact: bool }
/// A value as people write it. Money is rounded to the cent.
fn show(k: &Kind, v: &Expr, coin: Option<char>, unit: Option<&str>) -> Shown {
    let about = |text: String| Shown { text, exact: false };
    let r = v.as_rat();
    match k {
        Kind::Money => match &r {
            Some(r) if *r == num::round_to(r, 2) => Shown { text: if coin.is_some() || !r.is_int() { num::money(r, coin) } else { num::group(&r.to_string()) }, exact: true },
            // Less than one: the price of a gram or of a sheet of paper
            Some(r) if r.abs() < Rat::frac(1, 2) && *r == num::round_to(r, 5) => Shown { text: format!("{}{}", coin.map(String::from).unwrap_or_default(), num::show(r)), exact: true },
            Some(r) => about(num::money(r, coin)),
            None => about(num::money(&Rat::parse(&short(v, 18)).unwrap_or(Rat::from(0)), coin)),
        },
        Kind::Percent => {
            let p = match &r { Some(r) => r * &Rat::from(100), None => Rat::parse(&short(&neat(&Expr::call("Times", vec![Expr::from(100i64), v.clone()])), 12)).unwrap_or(Rat::from(0)) };
            match r.as_ref().and_then(|_| num::terminating(&p, 4)) { Some(t) => Shown { text: format!("{}%", num::group(&t)), exact: true }, None => about(format!("{}%", num::group(&num::sig(&p, if p.abs() < Rat::from(100) { 5 } else { 7 })))) }
        }
        Kind::Time => match &r { Some(r) if num::terminating(r, 4).is_some() => Shown { text: num::plural(r, "year"), exact: true }, _ => about(format!("{} years", short(v, 5))) },
        Kind::Count | Kind::Number => match r.as_ref().and_then(|r| num::terminating(r, 6)) { Some(t) => Shown { text: num::group(&t), exact: true }, None => about(short(v, 8)) },
        Kind::Of(w) => {
            let u = unit.unwrap_or(w);
            let x = r.and_then(|r| converted(&r, w, u));
            let name = if u == "l/100km" { "litres per 100 km".into() } else if let Some(x) = u.strip_prefix("mpg") { format!("miles per gallon{}", match x { "-uk" => " (UK)", _ => " (US)" }) } else if u == "l" { "litres".into() } else { u.to_string() };
            match x.as_ref().map(|x| (num::terminating(x, 4), x)) { Some((Some(t), _)) => Shown { text: format!("{} {name}", num::group(&t)), exact: true }, Some((None, x)) => about(format!("{} {name}", num::group(&num::sig(x, 6)))), None => about(format!("{} {name}", short(v, 6))) }
        }
    }
}
fn converted(r: &Rat, from: &str, to: &str) -> Option<Rat> {
    if from == to { return Some(r.clone()) }
    if from == "l/100km" { return Some(economy(to).filter(|_| !r.is_zero())? / r.clone()) }
    Some(r * &(unit::unit(from)?.factor / unit::unit(to)?.factor))
}
fn holds(c: &Expr, env: &BTreeMap<String, Expr>) -> bool {
    let all = c.args().iter().all(|a| a.variables().iter().all(|v| env.contains_key(&v.to_string())));
    if !all { return true }
    let v: Vec<f64> = c.args().iter().filter_map(|a| numeric::real(&worked(a, env)?)).collect();
    let [a, b] = v[..] else { return true };
    match c.head_name() { Some("Greater") => a > b, Some("GreaterEqual") => a >= b, Some("Less") => a < b, Some("LessEqual") => a <= b, Some("Unequal") => a != b, _ => true }
}
/// The answer of one situation to one way of reading the text, as a page; or why there is none.
struct Worked { value: Expr, found: Found }
fn answer(f: &Frame, s: &Said) -> Option<Result<Worked, String>> {
    let Some(want) = s.asks else {
        if s.given.len() < 2 { return None }
        return f.other.iter().filter(|q| !s.given.iter().any(|g| g.0 == **q)).find_map(|q| answer(f, &Said { asks: Some(*q), ..s.clone() }));
    };
    // Who counts in miles and gallons gets gallons
    let usual = || f.units.iter().find(|u| u.1 == want && s.typed.iter().any(|t| t.1.to_lowercase().replace(['-', '(', ')'], " ").ends_with(u.2.replace('-', " ").as_str()))).map(|u| u.0.clone());
    let s = &Said { unit: s.unit.clone().or_else(usual), ..s.clone() };
    // "40 mpg in l/100 km" gives what it asks for, in another unit
    let same = s.given.iter().any(|g| g.0 == want);
    if same && (s.unit.is_none() || s.given.len() > 1) { return None }
    let mut known: BTreeMap<usize, Expr> = s.given.iter().map(|(q, v)| (*q, Expr::rat(v.clone()))).collect();
    let usual: Vec<&(usize, Rat, String)> = f.unless.iter().filter(|u| !known.contains_key(&u.0)).collect();
    usual.iter().for_each(|u| { known.insert(u.0, Expr::rat(u.1.clone())); });
    let env = |known: &BTreeMap<usize, Expr>| known.iter().map(|(q, v)| (f.all[*q].name.clone(), v.clone())).collect::<BTreeMap<_, _>>();
    let broken = |known: &BTreeMap<usize, Expr>| f.checks.iter().find(|c| !holds(&c.0, &env(known))).map(|c| c.1.clone());
    if let Some(m) = broken(&known) { return Some(Err(m)) }
    let mut used: BTreeMap<usize, usize> = BTreeMap::new();
    while !known.contains_key(&want) {
        let (k, v) = f.rules.iter().enumerate().filter(|(_, r)| !known.contains_key(&r.to) && r.needs.iter().all(|n| known.contains_key(n))).find_map(|(k, r)| Some((k, worked(&r.formula, &env(&known))?)))?;
        known.insert(f.rules[k].to, v);
        used.insert(f.rules[k].to, k);
        if let Some(m) = broken(&known) { return Some(Err(m)) }
    }
    // What leads to the answer, from the front to the back. Every number that was told has to be among it
    let mut path = vec![want];
    let mut k = 0;
    while k < path.len() { if let Some(r) = used.get(&path[k]) { for n in &f.rules[*r].needs { if !path.contains(n) { path.push(*n) } } } k += 1 }
    if s.given.iter().any(|g| !path.contains(&g.0)) { return None }
    let text = |q: usize| show(&f.all[q].kind, &known[&q], s.coin, if q == want { s.unit.as_deref() } else { None });
    let (mut value, mut shown, mut whole) = (known[&want].clone(), text(want), None);
    if let (Kind::Count, Some(r)) = (&f.all[want].kind, value.as_rat()) {
        if !r.is_int() {
            whole = Some(format!("Exactly it is {}, and only whole ones count", shown.text));
            value = Expr::rat(Rat::from(num::ceil(&r)));
            shown = Shown { text: num::group(&value.to_string()), exact: true };
        }
    }
    let capital = |t: &str| crate::found::capital(t);
    let mut steps: Vec<(usize, Step)> = vec![];
    for (q, r) in used.iter().filter(|(q, _)| path.contains(q)) {
        let fill = |say: &dyn Fn(usize) -> String| {
            let t = &f.rules[*r].text;
            let (mut out, mut w) = (String::new(), String::new());
            for c in t.chars().chain([' ']) {
                if c.is_alphanumeric() { w.push(c); continue }
                out += &match f.all.iter().position(|x| x.name == w) { Some(k) => say(k), None if w == "Log" => "ln".into(), None => std::mem::take(&mut w) };
                w.clear();
                out.push(match c { '[' => '(', ']' => ')', c => c });
            }
            out.trim_end().replace('*', " × ")
        };
        let said = text(*q);
        let words = fill(&|k| f.all[k].say.clone());
        steps.push((*r, Step::new(format!("{} = {words}", capital(&f.all[*q].say)), format!("{} {} {}", fill(&|k| text(k).text.replace(',', "")), if said.exact { "=" } else { "≈" }, said.text))));
    }
    // In the order in which they can be worked out
    let mut ready: Vec<usize> = known.keys().filter(|q| !used.contains_key(q)).copied().collect();
    let mut order = vec![];
    while !steps.is_empty() {
        let k = steps.iter().position(|(r, _)| f.rules[*r].needs.iter().all(|n| ready.contains(n)))?;
        let (r, step) = steps.remove(k);
        ready.push(f.rules[r].to);
        order.push(step);
    }
    let told: Vec<String> = s.given.iter().map(|g| match s.typed.iter().find(|t| t.0 == g.0) { Some(t) if g.0 == want => t.1.clone(), Some(t) => format!("{} {}", f.all[g.0].say, t.1), None => format!("{} {}", f.all[g.0].say, text(g.0).text) }).collect();
    let rational = value.as_rat().is_some();
    let line = if shown.exact { shown.text.clone() } else { format!("≈ {}", shown.text) };
    let (grade, why) = if rational { (Grade::EXACT, if shown.exact { "Worked out in exact fractions, with no rounding along the way" } else { "Worked out in exact fractions and rounded only at the end" }) } else { (Grade::CERTIFIED, "Worked out exactly, and every digit that is shown is right") };
    let mut found = Found::new("everyday", format!("{} for {}", f.all[want].say, told.join(", "))).answer(&capital(&f.all[want].say), vec![line.into()], grade, why);
    if let Some(a) = found.answer.as_mut() { a.value = Some(match (&f.all[want].kind, &s.unit) {
        (Kind::Of(w), u) => match value.as_rat().and_then(|r| converted(&r, w, u.as_deref().unwrap_or(w))) { Some(r) => Expr::rat(r), None => value.clone() },
        _ => value.clone(),
    }) }
    found = usual.iter().filter(|u| path.contains(&u.0) && !u.2.is_empty()).fold(found, |x, u| x.as_usual(u.2.clone()));
    found = whole.into_iter().chain(s.american.then(|| AMERICAN.to_string())).fold(found, |x, n| x.as_usual(n));
    found = found.steps(order);
    // What follows from the same numbers
    for _ in 0..f.rules.len() {
        let next = f.rules.iter().filter(|r| !known.contains_key(&r.to) && r.needs.iter().all(|n| known.contains_key(n))).find_map(|r| { let v = worked(&r.formula, &env(&known))?; let mut k = known.clone(); k.insert(r.to, v.clone()); broken(&k).is_none().then_some((r.to, v)) });
        let Some((q, v)) = next else { break };
        known.insert(q, v);
    }
    let rows: Vec<Row> = known.iter().filter(|(q, _)| **q != want && !s.given.iter().any(|g| g.0 == **q) && !usual.iter().any(|u| u.0 == **q) && !f.all[**q].say.starts_with('-')).map(|(q, v)| { let x = show(&f.all[*q].kind, v, s.coin, None); Row::new(capital(&f.all[*q].say), format!("{}{}", if x.exact { "" } else { "≈ " }, x.text), if v.as_rat().is_some() { Grade::EXACT } else { Grade::CERTIFIED }) }).collect();
    found = found.rows("also", "From the same numbers", rows);
    found = f.notes.iter().filter(|n| n.0 == want).fold(found, |x, n| x.note(n.1.clone()));
    Some(Ok(Worked { value, found }))
}
/// The text as one of these situations. None: nobody here knows it, or it can be read in two ways that differ.
pub(crate) fn read(text: &str) -> Option<Result<Found, String>> {
    if text.len() > 400 || text.contains('\n') || !text.contains(|c: char| c.is_ascii_digit()) && !text.contains("double") && !text.contains("triple") { return None }
    let t = tokens(text)?;
    if t.len() > 60 { return None }
    let mut best: Option<Worked> = None;
    let mut why = None;
    for f in frames(&t) {
        let mut r = Reader { f, t: &t, work: 0 };
        let mut all = vec![];
        r.all(0, Said::default(), &mut all);
        if r.work > 40_000 { continue }
        for s in &all {
            match answer(f, s) {
                Some(Ok(w)) => match &best { Some(b) if b.value != w.value => return None, Some(_) => {} None => best = Some(w) },
                Some(Err(m)) => { why.get_or_insert(m); }
                None => {}
            }
        }
    }
    best.map(|w| Ok(w.found)).or(why.map(Err))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn say(t: &str) -> String {
        match read(t) { None => "none".into(), Some(Err(m)) => format!("! {m}"), Some(Ok(f)) => f.answer.expect("an answer").lines[0].text.trim_start_matches("≈ ").to_string() }
    }
    #[test]
    fn examples() {
        let mut bad = vec![];
        for f in FILES.iter().map(|f| Frame::read(f)) {
            for (q, a) in &f.examples { let s = say(q); if s != *a { bad.push(format!("{q}: {s}, and not {a}")) } }
            for q in &f.not { let s = say(q); if s != "none" { bad.push(format!("{q}: {s}, and not nothing")) } }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }
    /// A turn as somebody would say it, with the values in it. `pick` chooses among the words.
    fn spoken(p: &[Part], f: &Frame, v: &dyn Fn(usize) -> String, pick: usize, out: &mut Vec<String>) {
        for x in p {
            match x {
                Part::Word(w) => out.push(w.clone()),
                Part::Slot(q) => out.push(v(*q)),
                Part::Thing => out.push("bike".into()),
                Part::Unit(q) => out.push(match &f.all[*q].kind { Kind::Of(u) => u.clone(), _ => String::new() }),
                Part::Any(a) => spoken(&a[pick % a.len()], f, v, pick / a.len() + 1, out),
            }
        }
    }
    /// For every pair of a question and what is told, in both orders: what comes out is the quantity that was asked for.
    #[test]
    fn the_word_of_the_question_names_the_quantity() {
        let typed = |k: &Kind, n: &str| match k { Kind::Money | Kind::Count | Kind::Number => n.to_string(), Kind::Percent => format!("{n}%"), Kind::Time => format!("{n} years"), Kind::Of(u) => format!("{n} {u}") };
        let (mut answers, mut seen) = (0, 0);
        for f in FILES.iter().map(|f| Frame::read(f)) {
            let values = |q: usize| typed(&f.all[q].kind, ["12", "31", "7", "40", "23", "9", "5", "3"][q % 8]);
            let slots = |t: &Turn| { let mut v = vec![]; fn go(p: &[Part], v: &mut Vec<usize>) { for x in p { match x { Part::Slot(q) => v.push(*q), Part::Any(a) => a.iter().for_each(|a| go(a, v)), _ => {} } } } go(&t.parts, &mut v); v };
            let (asks, tells): (Vec<&Turn>, Vec<&Turn>) = f.turns.iter().partition(|t| t.asks.is_some());
            for a in &asks { for x in &tells { for y in &tells { for pick in 0..3 {
                if slots(x).iter().any(|q| slots(y).contains(q)) { continue }
                let one = |t: &Turn| { let mut v = vec![]; spoken(&t.parts, &f, &values, pick, &mut v); v.join(" ") };
                for q in [format!("{}, {} and {}", one(a), one(x), one(y)), format!("{} and {}. {}?", one(x), one(y), one(a))] {
                    seen += 1;
                    let Some(Ok(r)) = read(&q) else { continue };
                    answers += 1;
                    let title = r.answer.expect("an answer").title.to_lowercase();
                    let want = &f.all[a.asks.expect("a question")].say;
                    assert_eq!(title, want.to_lowercase(), "{q}");
                }
            } } } }
        }
        assert!(answers > 1000, "{answers} of {seen}");
    }
    #[test]
    fn numbers_as_typed() {
        let v = |t: &str| tokens(t).map(|v| v.into_iter().filter_map(|t| t.value).map(|(n, u)| format!("{n} {u:?}")).collect::<Vec<_>>().join(", "));
        assert_eq!(v("$1,200.50 at 3.5% for 18 months").as_deref(), Some("2401/2 Coin('$'), 7/200 Percent, 3/2 Years"));
        assert_eq!(v("a 30-year loan of 200k").as_deref(), Some("30 Years, 200000 None"));
        assert_eq!(v("40MPG or 6 litres per 100 km").as_deref(), Some("40 Of(\"mpg\"), 6 Of(\"l/100km\")"));
        for t in ["2x + 3", "30x30", "1,5", "2026-12-31"] { assert_eq!(v(t), None, "{t}") }
    }
}
