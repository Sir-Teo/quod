//! Reads whole questions about money and time. Dates, amounts and currencies stand in any order, `what was 10 dollars in
//! 1950 worth in 2020`, so a text is first cut into things, and every word that is left over has to be known as well.
use crate::data::{by_code, by_word, good, Coin, Good};
use quod_area::unit::{self, quantity};
use quod_expr::Expr;
use quod_num::Rat;

/// Year, month and day; 0 where it was not said.
pub type Time = [i64; 3];

#[derive(Clone)]
enum Item {
    Sum(Rat, &'static Coin),
    Number(Rat),
    Percent,
    Coin(&'static Coin),
    Good(&'static Good),
    Place(&'static str),
    Time(Time),
    Now,
    /// And whether it says how often: "yearly" and not "years".
    Every(&'static str, bool),
    Word(String),
}
use Item::*;

const MONTHS: [&str; 12] = ["january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december"];
const PLACES: &[(&str, &str)] = &[
    ("US", "us|usa|u.s|u.s.a|america|united states|the united states|the us|the usa|american|united states of america"),
    ("UK", "uk|u.k|britain|great britain|united kingdom|england|the uk|the united kingdom|british"),
    ("EA", "eurozone|euro area|the eurozone|the euro area|euro zone|the euro zone"),
];
/// How often something happens, with the words for it.
pub const EVERY: &[(&str, &str)] = &[
    ("hour", "hour|hours|hr|hrs|h|hourly"),
    ("day", "day|days|daily"),
    ("week", "week|weeks|wk|weekly"),
    ("month", "month|months|monthly|mo"),
    ("year", "year|years|yr|yrs|yearly|annual|annually|annum"),
];
pub fn month(w: &str) -> Option<i64> {
    let w = w.trim_end_matches('.');
    MONTHS.iter().position(|m| *m == w || w.len() > 2 && (*m).starts_with(w) && w.len() < 5).map(|k| k as i64 + 1)
}
pub fn said_time(e: &Expr) -> String {
    // The tables have months, so that is what a day stands for
    time(e).map_or("today".into(), |t| by([t[0], t[1], 0]))
}
/// `Italian lira`: the capital of the name in front of the word for one.
pub fn one_of(c: &Coin) -> String {
    let w = c.words.split('|').next().unwrap_or(c.name);
    match c.name.split_once(' ') { Some((p, _)) if w.to_lowercase().starts_with(&p.to_lowercase()) => format!("{p}{}", &w[p.len()..]), _ => w.into() }
}
/// `3 June 2015`, `June 2015`, `2015`
pub fn by(t: Time) -> String {
    match t { [y, 0, _] => y.to_string(), [y, m, 0] => format!("{} {y}", named_month(m)), [y, m, d] => format!("{d} {} {y}", named_month(m)) }
}
pub fn named_month(m: i64) -> String {
    let m = MONTHS[(m - 1).clamp(0, 11) as usize];
    m[..1].to_uppercase() + &m[1..]
}
/// `2015`, `{2015, 6}` or `{2015, 6, 3}`.
pub fn time(e: &Expr) -> Option<Time> {
    if let Some(y) = e.as_i64() {
        return (1000..3000).contains(&y).then_some([y, 0, 0]);
    }
    let v: Vec<i64> = e.args_of("List")?.iter().map(Expr::as_i64).collect::<Option<_>>()?;
    let (y, m, d) = match v[..] { [y, m] => (y, m, 0), [y, m, d] if d > 0 => (y, m, d), _ => return None };
    let days = match m { 2 if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) => 29, 2 => 28, 4 | 6 | 9 | 11 => 30, _ => 31 };
    ((1000..3000).contains(&y) && (1..=12).contains(&m) && d <= days).then_some([y, m, d])
}
pub fn time_of(t: Time) -> Expr {
    match t { [y, 0, _] => Expr::from(y), [y, m, 0] => Expr::ints(vec![y, m]), t => Expr::ints(t.to_vec()) }
}
/// So much of a currency. Those that have no unit in the language are a pair, `{100, "DEM"}`.
pub fn sum_of(v: Rat, c: &Coin) -> Expr {
    let unit = if c.code == "USD" { "$" } else { c.code };
    if unit::unit(unit).is_some() { quantity(Expr::rat(v), unit) } else { Expr::list(vec![Expr::rat(v), Expr::str(c.code)]) }
}
pub fn sum(e: &Expr) -> Option<(Rat, &'static Coin)> {
    let [v, c] = e.args_of("Quantity").or_else(|| e.args_of("List"))? else { return None };
    Some((v.as_rat()?, by_code(c.as_str()?)?))
}
pub fn said_sum(e: &Expr) -> String {
    sum(e).map_or_else(|| e.to_string(), |(v, c)| format!("{} {}", plain(&v), if v == Rat::from(1) { one_of(c) } else { c.name.into() }))
}
/// 1250.5, with no more decimals than it has.
pub fn plain(v: &Rat) -> String {
    Expr::real(v.to_f64()).as_real().map_or(String::new(), |x| format!("{x}"))
}

fn numeral(t: &str) -> Option<Rat> {
    let (t, k) = match t.char_indices().last() { Some((j, 'k')) => (&t[..j], 1000), Some((j, 'm')) if t.len() > 1 => (&t[..j], 1_000_000), _ => (t, 1) };
    if !t.starts_with(|c: char| c.is_ascii_digit() || c == '.') || t.contains('/') { return None }
    unit::typed(t)?.as_rat().map(|r| &r * &Rat::from(k))
}
fn spelt(t: &str) -> Option<i64> {
    Some(match t { "a" | "an" | "one" => 1, "two" => 2, "three" => 3, "four" => 4, "five" => 5, "ten" => 10, "twenty" => 20, "fifty" => 50, "hundred" => 100, "thousand" => 1000, _ => return None })
}
/// `15th` is 15.
fn day(t: &str) -> Option<i64> {
    let d = t.trim_end_matches(["st", "nd", "rd", "th"].iter().find(|e| t.ends_with(**e)).copied().unwrap_or(""));
    d.parse().ok().filter(|d| (1..32).contains(d))
}
fn items(t: &str) -> Option<Vec<Item>> {
    if t.len() > 200 || t.contains(['=', '[', '{', ';', '+', '*', '^', '"']) { return None }
    let t = t.trim().to_lowercase().replace('\u{2019}', "'").replace("'s", "").replace("what is", "is");
    let t = t.trim_end_matches(['?', '.', '!']);
    // Signs stand on their own, and a number does not stick to what follows it
    let mut s = String::new();
    let b: Vec<char> = t.chars().collect();
    for (k, c) in b.iter().enumerate() {
        let (before, next) = (k.checked_sub(1).map(|j| b[j]), b.get(k + 1));
        match c {
            '$' if before.is_some_and(char::is_alphabetic) => s.push('$'),
            '$' | '€' | '£' | '¥' | '₹' | '%' => { s.push(' '); s.push(*c); s.push(' ') }
            ',' if !(before.is_some_and(|c| c.is_ascii_digit()) && next.is_some_and(char::is_ascii_digit)) => s.push(' '),
            '/' if !before.zip(next).is_some_and(|(a, b)| a.is_ascii_digit() && b.is_ascii_digit()) => s.push_str(" per "),
            '-' if before.is_some_and(char::is_alphabetic) || next.is_some_and(|c| c.is_alphabetic()) => s.push(if s.ends_with(" d") || s == "d" { '-' } else { ' ' }),
            '(' | ')' | ':' => s.push(' '),
            c if c.is_alphabetic() && before.is_some_and(|c| c.is_ascii_digit()) && !(matches!(c, 'k' | 'm' | 's' | 't' | 'n' | 'r') && next.is_none_or(|c| !c.is_alphabetic() || matches!(c, 't' | 'd' | 'h'))) => { s.push(' '); s.push(*c) }
            c => s.push(*c),
        }
    }
    let w: Vec<&str> = s.split_whitespace().collect();
    if w.len() > 40 { return None }
    let coin = |k: usize| (1..4usize).rev().filter(|n| k + n <= w.len()).find_map(|n| Some((by_word(&w[k..k + n].join(" "))?, n)));
    let year = |x: &str| x.parse::<i64>().ok().filter(|y| x.len() == 4 && (1000..2200).contains(y));
    let (mut v, mut k): (Vec<Item>, usize) = (vec![], 0);
    while k < w.len() {
        let at = |j: usize| w.get(k + j).copied().unwrap_or("");
        // Names of several words, the longest first
        let words = |f: &dyn Fn(&str) -> Option<Item>| (1..6usize).rev().filter(|n| k + n <= w.len()).find_map(|n| Some((f(&w[k..k + n].join(" "))?, n)));
        let place = |x: &str| PLACES.iter().find(|p| p.1.split('|').any(|y| y == x)).map(|p| Place(p.0));
        // A date: 3 june 2015, june 3 2015, june 2015, 2015-06, 2015
        let of = |j: usize| if at(j) == "of" { j + 1 } else { j };
        let date = match (day(at(0)), month(at(of(1)))) {
            (Some(d), Some(m)) => year(at(of(1) + 1)).map(|y| ([y, m, d], of(1) + 2)),
            _ => match month(at(0)) {
                Some(m) => day(at(1)).and_then(|d| Some(([year(at(2))?, m, d], 3))).or_else(|| year(at(of(1))).map(|y| ([y, m, 0], of(1) + 1))),
                None => at(0).split_once('-').and_then(|(y, m)| Some(([year(y)?, m.parse().ok().filter(|m| (1..13).contains(m))?, 0], 1))),
            },
        };
        let sign = |x: &str| match x { "$" => Some("USD"), "€" => Some("EUR"), "£" => Some("GBP"), "¥" => Some("JPY"), "₹" => Some("INR"), _ => None };
        let big = |j: usize| match at(j) { "million" => Some(1_000_000), "thousand" | "grand" => Some(1000), "billion" => Some(1_000_000_000), "hundred" => Some(100), _ => None };
        let (item, n) = if let Some((d, n)) = date {
            (Time(d), n)
        } else if let Some((c, x)) = sign(at(0)).zip(numeral(at(1))) {
            let more = big(2);
            (Sum(&x * &Rat::from(more.unwrap_or(1)), by_code(c)?), 2 + more.is_some() as usize)
        } else if let Some(g) = words(&|x| good(x).map(Good)) {
            g
        } else if let Some((c, n)) = coin(k).filter(|c| c.1 > 1) {
            (Coin(c), n)
        } else if let Some(p) = words(&place) {
            p
        } else if let Some(x) = numeral(at(0)).or_else(|| spelt(at(0)).map(Rat::from)) {
            let more = big(1);
            let (x, n) = (&x * &Rat::from(more.unwrap_or(1)), 1 + more.is_some() as usize);
            let written = numeral(at(0)).is_some();
            // "in 2020 dollars" is money of that year
            let money = matches!(v.last(), Some(Word(p)) if p == "in") && v.iter().any(|i| matches!(i, Sum(..) | Number(..)));
            match (coin(k + n), year(at(0)).filter(|_| more.is_none())) {
                (Some((_, m)), Some(y)) if money => (Time([y, 0, 0]), n + m),
                (Some((c, m)), _) => (Sum(x, c), n + m),
                (None, Some(y)) => (Time([y, 0, 0]), 1),
                _ if matches!(at(n), "cent" | "cents" | "¢" | "pence" | "p") => (Sum(&x * &Rat::frac(1, 100), by_code(if at(n).starts_with('p') { "GBP" } else { "USD" })?), n + 1),
                _ if matches!(at(n), "%" | "percent") => (Percent, n + 1),
                _ if written || more.is_some() || at(0).len() > 2 => (Number(x), n),
                _ => (Word(at(0).into()), 1),
            }
        } else if matches!(at(0), "today" | "now" | "nowadays" | "currently" | "todays" | "present" | "current") {
            (Now, 1)
        } else if let Some(e) = EVERY.iter().find(|e| e.1.split('|').any(|x| x == at(0))) {
            (Every(e.0, at(0).ends_with("ly") || at(0) == "annual"), 1)
        } else if let Some((c, n)) = coin(k) {
            (Coin(c), n)
        } else {
            (Word(at(0).into()), 1)
        };
        v.push(item);
        k += n;
    }
    Some(v)
}
/// Words that stand around such questions and change nothing.
const LINKS: &str = "a an the in to into of for on at by from with is are was were be been be would will could did do does what how much many it that this and as it, me i my you we they if back have had has about there or worth equal equals equivalent value convert converted converting calculate tell show find get buy one per amount money";
const EXCHANGE: &str = "exchange rate rates conversion change currency vs versus against average cost during";
const PAST: &str = "cost costs inflation adjusted adjust adjusting purchasing buying power buy real terms price prices since between until worthy today's nominal then same after calculator considering accounting";
const RISE: &str = "inflation rate prices price consumer cost living risen rise rose increase increased gone up went change changed between since until cumulative total average yearly over level annual cpi index percent much during";
const GOODS: &str = "price prices cost costs rate per ounce oz troy barrel gallon pound average during since between until expensive market pump dollars year yearly annual historical historic";
const CHART: &str = "chart graph plot history over time years trend historical historic diagram curve";

fn only(v: &[Item], lists: &[&str]) -> bool {
    v.iter().all(|i| match i { Word(w) => lists.iter().chain([&LINKS]).any(|l| l.split(' ').any(|x| x == w)), _ => true })
}
fn says(v: &[Item], words: &str) -> bool {
    v.iter().any(|i| matches!(i, Word(w) if words.split(' ').any(|x| x == w)))
}
/// Exchange, prices of the past, inflation and pay: one call for the whole question, or nothing.
pub fn question(t: &str) -> Option<Expr> {
    let e = call(t)?;
    // What was not said is what the entry assumes: with it the question is written out for the reader in full
    let more: &[Expr] = &match (e.head_name()?, e.args().len()) {
        ("CurrencyConvert" | "InflationAdjust", 2) => vec![Expr::str("today")],
        ("InflationHistory", 1) => vec![Expr::from(0)],
        ("InflationRate", 1) => vec![Expr::str("all")],
        ("PayConvert", 3) => vec![Expr::from(40)],
        ("CommodityPrice", 1) => vec![Expr::str("today")],
        _ => return Some(e),
    };
    Some(Expr::apply(e.head().clone(), [e.args(), more].concat()))
}
fn call(t: &str) -> Option<Expr> {
    if let Some(h) = crate::pay::read_heap(t.trim_end_matches('?')) { return Some(Expr::call("CoinsWorth", vec![h])) }
    if let Some(e) = crate::pay::read_offer(t) { return Some(e) }
    let v = items(t)?;
    if v.iter().any(|i| matches!(i, Percent)) { return None }
    if v.iter().any(|i| matches!(i, Every(..))) && !v.iter().any(|i| matches!(i, Good(_) | Place(_) | Time(_))) {
        return crate::pay::question(&v.iter().map(piece).collect::<Vec<_>>());
    }
    let years = v.iter().any(|i| matches!(i, Every("year" | "month", _)));
    if v.iter().any(|i| matches!(i, Every("hour" | "day" | "week", _))) { return None }
    let chart = says(&v, "chart graph plot history trend curve diagram") || says(&v, "over") && (years || says(&v, "time"));
    let times: Vec<Time> = v.iter().filter_map(|i| if let Time(t) = i { Some(*t) } else { None }).collect();
    let now = v.iter().any(|i| matches!(i, Now));
    let name = |c: &Coin| Expr::str(c.code);
    if let [g] = v.iter().filter_map(|i| if let Good(g) = i { Some(g) } else { None }).collect::<Vec<_>>()[..] {
        let plain = !v.iter().any(|i| matches!(i, Sum(..) | Number(_) | Place("UK" | "EA"))) && only(&v, &[GOODS, CHART]);
        if !plain || times.len() > 2 || says(&v, "many") || !(chart || !times.is_empty() || says(&v, "price prices cost costs rate worth much value expensive")) { return None }
        if chart || times.len() == 2 {
            return Some(Expr::call("CommodityHistory", [Expr::str(g.name)].into_iter().chain(times.iter().map(|t| Expr::from(t[0]))).collect()));
        }
        return Some(Expr::call("CommodityPrice", [Expr::str(g.name)].into_iter().chain(times.first().map(|t| time_of(*t))).collect()));
    }
    let coins: Vec<(usize, &'static Coin, Option<&Rat>)> = v.iter().enumerate().filter_map(|(k, i)| match i { Sum(x, c) => Some((k, *c, Some(x))), Coin(c) => Some((k, *c, None)), _ => None }).collect();
    let place = v.iter().find_map(|i| if let Place(p) = i { Some(*p) } else { None });
    if v.iter().any(|i| matches!(i, Number(_))) { return None }
    match coins[..] {
        [a, b] if a.1.code != b.1.code => {
            if place.is_some() || times.len() > 1 || !only(&v, &[EXCHANGE, CHART]) { return None }
            if chart { return a.2.or(b.2).is_none().then(|| Expr::call("ExchangeRateHistory", vec![name(a.1), name(b.1)])) }
            // "how many dollars was one euro", "dollars in a euro"
            let turned = a.2.is_none() && b.2.is_some() || a.2.is_none() && b.2.is_none() && matches!((v.first(), v.get(1)), (Some(Word(w)), Some(Word(m))) if w == "how" && m == "many");
            let (from, to) = if turned { (b, a) } else { (a, b) };
            let one = Rat::from(1);
            Some(Expr::call("CurrencyConvert", [sum_of(from.2.unwrap_or(&one).clone(), from.1), name(to.1)].into_iter().chain(times.first().map(|t| time_of(*t))).collect()))
        }
        [(k, c, Some(x)), ref rest @ ..] if rest.iter().all(|r| r.1.code == c.code && r.2.is_none()) => {
            let home = match c.code { "USD" => "US", "GBP" => "UK", "EUR" => "EA", _ => return None };
            if place.is_some_and(|p| p != home) || chart || !only(&v, &[PAST]) { return None }
            // The year behind the amount is the one it is from
            let at: Vec<(usize, Option<Time>)> = v.iter().enumerate().filter_map(|(k, i)| match i { Time(t) => Some((k, Some(*t))), Now => Some((k, None)), _ => None }).collect();
            let from = at.iter().find(|x| x.0 > k).or(at.first())?;
            let to = at.iter().find(|x| x.0 != from.0);
            if at.len() > 2 || from.1.is_none() && to.is_none_or(|t| t.1.is_none()) { return None }
            let one = |t: &Option<Time>| t.map_or(Expr::str("today"), time_of);
            Some(Expr::call("InflationAdjust", [sum_of(x.clone(), c), one(&from.1)].into_iter().chain(to.filter(|t| t.1.is_some()).map(|t| one(&t.1))).collect()))
        }
        ref few if few.len() < 2 => {
            let home = match few.first().map(|c| c.1.code) { None => place, Some("USD") => Some("US"), Some("GBP") => Some("UK"), Some("EUR") => Some("EA"), _ => return None };
            let about = says(&v, "inflation cpi") || says(&v, "prices living") && says(&v, "risen rise rose increase increased up change changed") || !few.is_empty() && says(&v, "power");
            if !about || !only(&v, &[RISE, CHART, PAST]) || place.is_some() && home != place { return None }
            let home = home.map(Expr::str);
            let us = || home.clone().unwrap_or(Expr::str("US"));
            match times[..] {
                _ if chart || !few.is_empty() && times.is_empty() => Some(Expr::call("InflationHistory", [us()].into_iter().chain(times.first().map(|t| Expr::from(t[0]))).collect())),
                [a, b] => Some(Expr::call("InflationBetween", vec![time_of(a), time_of(b), us()])),
                [a] if now || says(&v, "since cumulative") => Some(Expr::call("InflationBetween", vec![time_of(a), Expr::str("today"), us()])),
                [a] if !says(&v, "between") => Some(Expr::call("InflationRate", [time_of(a)].into_iter().chain(home).collect())),
                [] if now || says(&v, "rate") => Some(Expr::call("InflationRate", [Expr::str("today")].into_iter().chain(home).collect())),
                _ => None,
            }
        }
        _ => None,
    }
}
/// What the sums with pay see of a question.
pub enum Piece<'a> {
    Sum(&'a Rat, Option<&'static Coin>),
    Every(&'static str, bool),
    Word(&'a str),
    Other,
}
fn piece(i: &Item) -> Piece<'_> {
    match i { Sum(x, c) => Piece::Sum(x, Some(c)), Number(x) => Piece::Sum(x, None), Every(e, often) => Piece::Every(e, *often), Word(w) => Piece::Word(w), _ => Piece::Other }
}
pub fn linked(w: &str) -> bool {
    LINKS.split(' ').any(|x| x == w)
}

// ---------- what stands in one place of a phrase ----------

pub fn read_sum(t: &str) -> Option<Expr> {
    match &items(t)?[..] { [Sum(x, c)] => Some(sum_of(x.clone(), c)), _ => None }
}
/// An amount in a currency, or a plain number: `60k`, `$20`, `4.99`.
pub fn read_price(t: &str) -> Option<Expr> {
    match &items(t)?[..] { [Sum(x, c)] if unit::unit(c.code).is_some() => Some(sum_of(x.clone(), c)), [Number(x)] => Some(Expr::rat(x.clone())), [Time([y, 0, 0])] => Some(Expr::from(*y)), _ => None }
}
pub fn is_price(e: &Expr) -> bool {
    price(e).is_some_and(|p| !p.0.is_neg())
}
/// A number as it was written: a decimal of the notebook is a machine number there, and 80.5 means 161/2 here as well as on the page.
pub fn written(e: &Expr) -> Option<Rat> {
    e.as_rat().or_else(|| Rat::parse(&format!("{}", e.as_real().filter(|x| x.is_finite())?)))
}
/// The number, and the unit of the money, or nothing.
pub fn price(e: &Expr) -> Option<(Rat, String)> {
    match e.args_of("Quantity") {
        Some([v, u]) => Some((written(v)?, u.as_str().filter(|u| by_code(u).is_some())?.into())),
        _ => Some((written(e)?, String::new())),
    }
}
pub fn read_time(t: &str) -> Option<Expr> {
    match &items(t)?[..] { [Time(t)] => Some(time_of(*t)), [Now] => Some(Expr::str("today")), _ => None }
}
pub fn is_time(e: &Expr) -> bool {
    time(e).is_some() || e.as_str() == Some("today")
}
pub fn read_coin(t: &str) -> Option<Expr> {
    by_word(&t.trim().to_lowercase()).map(|c| Expr::str(c.code))
}
pub fn is_coin(e: &Expr) -> bool {
    e.as_str().is_some_and(|c| by_code(c).is_some())
}
pub fn said_coin(e: &Expr) -> String {
    e.as_str().and_then(by_code).map_or(String::new(), |c| c.name.into())
}
pub fn read_good(t: &str) -> Option<Expr> {
    good(&t.trim().to_lowercase()).map(|g| Expr::str(g.name))
}
pub fn is_good(e: &Expr) -> bool {
    e.as_str().is_some_and(|n| crate::data::GOODS.iter().any(|g| g.name == n))
}
pub fn read_place(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase();
    PLACES.iter().find(|p| p.1.split('|').any(|x| x == t)).map(|p| Expr::str(p.0))
}
pub fn is_place(e: &Expr) -> bool {
    e.as_str().is_some_and(|n| PLACES.iter().any(|p| p.0 == n))
}
pub fn said_place(e: &Expr) -> String {
    match e.as_str() { Some("US") => "the United States", Some("UK") => "the United Kingdom", Some("EA") => "the euro area", _ => "" }.into()
}
