//! Sentences in which everything hangs on what each number is: "km per mile" asks how many kilometres one mile has, "3 eggs make 12
//! pancakes, eggs for 40" asks for eggs, and in "80 and 90 weighted 2 and 3" the last two numbers are weights. They are read here,
//! before anybody else, by what their words say. Where the words leave open which number is which, the page asks back.
//!
//! `honest` and `lettered` keep the other half of the promise for all readers: a sentence of which a word was replaced or left out gets
//! an answer without a grade, and one of which a word was taken for a letter gets none.
use crate::page::{Grade, Page, Problem};
use crate::teller::{Pair, Turn};
use crate::words::fits;
use quod_area::unit::{self, Unit};
use quod_num::Rat;

/// The question in words that a reader knows and what the page says about it, or a sentence that asks back.
type Heard = Result<Pair, String>;

pub(crate) fn read(t: &str) -> Turn {
    match heard(t) { None => Turn::No, Some(Ok(s)) => Turn::To(s.into()), Some(Err(m)) => Turn::Stop(m) }
}
fn heard(t: &str) -> Option<Heard> {
    let t = t.trim().trim_end_matches(['?', '.', '!', ' ']);
    if t.len() > 300 || t.contains(['\n', '"', '[', '{']) { return None }
    per(t).or_else(|| {
        // The names of units need their capitals; what follows does not
        let low = t.to_lowercase();
        let t = low.trim_start_matches("please ").trim();
        weighted(t).or_else(|| counted(t)).or_else(|| percentile(t)).or_else(|| paid(t)).or_else(|| mapped(t)).or_else(|| fuel(t)).or_else(|| pizzas(t)).or_else(|| moments(t)).or_else(|| tour(t)).or_else(|| longest(t)).or_else(|| three(t))
    })
}
/// Is it said here which number is which? Then no other reader has to find it out.
pub fn plain(t: &str) -> bool {
    matches!(read(t), Turn::To(_))
}
/// Only the sentences that ask back.
pub fn unsaid(t: &str) -> Option<String> {
    if let Turn::Stop(m) = read(t) { Some(m) } else { before_or_after(t) }
}
/// "It costs 340 euros. It was reduced by 15 %. How much was the reduction?" The price may be the one of today or the one before
fn before_or_after(t: &str) -> Option<String> {
    let low = t.to_lowercase();
    let has = |v: &[&str]| v.iter().any(|w| low.contains(w));
    let cut = low.find(" was reduced by ").or_else(|| low.find(" has been reduced by "))?;
    // "A price of 200 euros was reduced" names the one that was reduced
    let (before, by) = low[..cut].rsplit_once(". ")?;
    let told = before.contains(" costs ") && !by.contains(|c: char| c.is_ascii_digit()) && low.contains('%');
    let asked = has(&["was the reduction", "is the reduction", "was the discount", "is the discount"]) && !has(&["percent", " now", " before", " after", " original"]);
    (told && asked).then(|| "Is the price the one before the reduction or the one after it? Say \"it now costs\" for the price after it, or \"it cost\" for the one before.".into())
}
fn yes(q: String, note: impl Into<String>) -> Option<Heard> {
    Some(Ok((q, Some(note.into()).filter(|n| !n.is_empty()))))
}
fn number(w: &str) -> Option<Rat> {
    let w = w.trim_end_matches([',', ';', ':']);
    if !w.starts_with(|c: char| c.is_ascii_digit() || c == '.') { return None }
    match w.split_once('/') {
        Some((a, b)) => Some(Rat::parse(a)? / Rat::parse(b).filter(|b| !b.is_zero())?),
        None => Rat::parse(w),
    }
}
fn is(w: &str, list: &str) -> bool {
    list.split(' ').any(|x| x == w)
}
/// Without an s at its end: eggs and egg, biscuits and biscuit, boxes and box.
fn stem(w: &str) -> &str {
    let w = w.trim_matches(|c: char| !c.is_alphanumeric());
    if ["ches", "shes", "xes", "sses", "oes"].iter().any(|e| w.ends_with(e)) { &w[..w.len() - 2] } else if w.len() > 3 && !w.ends_with("ss") { w.strip_suffix('s').unwrap_or(w) } else { w }
}

// ---------- so many of these in one of those ----------
const COINS: &str = "dollar usd $ euro eur € pound gbp £ sterling yen jpy ¥ franc chf rupee inr yuan cny renminbi rmb krona kronor sek krone kroner nok dkk zloty pln won krw real reais brl peso mxn ruble rouble rub lira try cad aud nzd rand zar forint huf shekel ils baht thb";
const CENTS: &[(&str, &str)] = &[("cent", "dollar usd $ euro eur €"), ("penny pennies pence", "pound gbp £ sterling")];
const ANGLES: &str = "degree degrees deg radian radians rad turn turns revolution revolutions gradian gradians gon arcminute arcminutes arcsecond arcseconds";
const SHARES: &str = "percent % ppm ppb permille";
fn coin(t: &str) -> Option<&str> {
    let t = t.trim();
    let w: Vec<&str> = t.split(' ').collect();
    let last = w.last()?;
    let known = |w: &str| is(&w.to_lowercase(), COINS) || is(stem(&w.to_lowercase()), COINS);
    (w.len() < 4 && known(last) && w.iter().all(|w| w.chars().all(char::is_alphabetic) || known(w))).then_some(t)
}
fn measure(t: &str) -> Option<Unit> {
    if t.is_empty() || t.starts_with(|c: char| c.is_ascii_digit()) { return None }
    // A calorie without more words is the small one, and the page says so
    let t = if is(&t.to_lowercase(), "calorie calories") { "cal" } else { t };
    let fluid = |t: &str| t.strip_prefix("us ").or(t.strip_prefix("imperial ")).is_some_and(|u| unit::unit(u).is_some()).then(|| t.to_string());
    unit::unit(t).or_else(|| unit::unit(&t.to_lowercase())).or_else(|| fluid(t).and_then(|t| unit::unit(&t)))
}
/// "km per mile", "how many seconds are there per hour", "dollars per euro in march 2024": how many of the first make one of the second.
fn per(t: &str) -> Option<Heard> {
    let low = t.to_lowercase();
    if low.len() != t.len() { return None }
    let mut from = 0;
    let mut asks = false;
    while let Some(w) = ["what is ", "what's ", "whats ", "what are ", "the ", "number of ", "how many ", "how much ", "exchange rate ", "rate of ", "rate in ", "rate "].iter().find(|w| low[from..].starts_with(**w)) {
        asks |= w.starts_with("how") || w.starts_with("number");
        from += w.len();
    }
    let (t, low) = (&t[from..], &low[from..]);
    let joins: &[&str] = if asks { &[" are there per ", " are in one ", " are in a ", " are in an ", " per ", " to the ", " to a ", " to an ", " to one ", " for a ", " for an ", " for one ", " for each ", " for every ", " in one ", " in each ", " in every "] } else { &[" per ", " to the ", " for one ", " for each ", " for every "] };
    let (k, j) = joins.iter().find_map(|j| Some((low.find(j)?, j)))?;
    let (a, rest) = (t[..k].trim(), t[k + j.len()..].trim());
    let rest = rest.trim_end_matches(" are there").trim_end_matches(" is it").trim();
    let rest = rest.strip_prefix("one ").or(rest.strip_prefix("1 ")).unwrap_or(rest);
    if a.contains(|c: char| c.is_ascii_digit()) && !a.contains('^') || rest.contains(" per ") || a.is_empty() { return None }
    // When it was belongs to the rate
    let cut = [" in ", " on ", " at the ", " as of "].iter().filter_map(|w| rest.to_lowercase().find(w)).min();
    let now = [" today", " now", " right now", " yesterday"].iter().find_map(|w| rest.to_lowercase().strip_suffix(w).map(str::len));
    let (b, when) = match (cut, now) { (Some(k), _) => rest.split_at(k), (_, Some(k)) => (&rest[..k], ""), _ => (rest, "") };
    let b = b.trim_end_matches(" exchange rate").trim_end_matches(" rate");
    if let (Some(a), Some(b)) = (coin(a), coin(b)) {
        // Both a weight and a currency
        if unit::unit(&a.to_lowercase()).is_none_or(|u| u.coin.is_some()) || unit::unit(&b.to_lowercase()).is_none_or(|u| u.coin.is_some()) {
            if [a, b].iter().any(|x| is(&x.to_lowercase(), "franc francs")) {
                return Some(Err("Which franc is meant? Several countries have had one. Say \"Swiss francs\" or \"French francs\".".into()));
            }
            return yes(format!("1 {b} in {a}{when}"), "\"Per\" asks how much of the first one of the second is worth");
        }
    }
    let (sa, sb) = (a.to_lowercase(), b.to_lowercase());
    if when.is_empty() && CENTS.iter().any(|(c, of)| (is(&sa, c) || is(stem(&sa), c)) && (is(&sb, of) || is(stem(&sb), of))) {
        return yes("100 * 1".into(), format!("100 {a} make one {b}"));
    }
    if !when.is_empty() { return None }
    let (u, v) = (measure(a)?, measure(b)?);
    // Miles per hour is a speed. A number of radians and one of percent are both without a unit, and are not the same thing
    let bare = u.dim.iter().all(|d| *d == 0);
    if u.dim != v.dim || bare && ![ANGLES, SHARES].iter().any(|l| is(&sa, l) && is(&sb, l)) && !(sa.contains("bit") || sa.contains("byte")) { return None }
    // Degrees of heat: one step of the one scale in steps of the other
    if !u.zero.is_zero() || !v.zero.is_zero() {
        return yes(format!("{}", &v.factor / &u.factor), format!("This is how many steps of {a} are as large as one step of {b}. The two scales begin at different places, so a temperature is converted otherwise, as in \"20 C in F\""));
    }
    yes(format!("1 {b} in {a}"), format!("\"{a} per {b}\" asks how many {a} one {b} has"))
}

// ---------- means and places in a list ----------
/// Numbers with commas, spaces or "and" between them. A share in percent stays one.
fn list(t: &str) -> Option<Vec<String>> {
    let t = ["the ", "values ", "numbers ", "scores ", "marks ", "grades "].iter().fold(t, |t, w| t.strip_prefix(w).unwrap_or(t));
    let v: Vec<String> = t.replace(" and ", " ").replace([',', ';'], " ").split_whitespace().map(String::from).collect();
    (!v.is_empty() && v.iter().all(|w| number(w.trim_start_matches('-').trim_end_matches('%')).is_some())).then_some(v)
}
/// 80 weighted 2
fn pair<'a>(p: &&'a str) -> Option<(&'a str, &'a str)> {
    [" with a weight of ", " with weight ", " weighted by ", " weighted ", " weight "].iter().find_map(|j| p.split_once(j)).filter(|(a, b)| number(a).is_some() && number(b.trim_end_matches('%')).is_some())
}
fn weighted(t: &str) -> Option<Heard> {
    if !t.contains("weight") || !["average", "mean", "avg"].iter().any(|w| crate::words::has_word(t, &[w])) { return None }
    let done = |v: Vec<String>, w: Vec<String>| {
        if v.len() != w.len() {
            return Some(Err(format!("Every value needs a weight of its own, and here are {} values and {} weights. Ask as in \"average of 80 and 90 weighted 2 and 3\".", v.len(), w.len())));
        }
        yes(format!("weighted average of {} with weights {}", v.join(", "), w.join(", ")), "The weights belong to the values in the order in which both were written")
    };
    // 80 weighted 2 and 90 weighted 3
    if let Some(c) = fits(t, "(what) (is) (the) (weighted) average|mean|avg (of) *").into_iter().next() {
        let all: Vec<&str> = c[0].split([',', ';']).flat_map(|p| p.split(" and ")).map(str::trim).filter(|p| !p.is_empty()).collect();
        if all.len() > 1 {
            if let Some(v) = all.iter().map(pair).collect::<Option<Vec<_>>>() {
                return done(v.iter().map(|x| x.0.into()).collect(), v.iter().map(|x| x.1.into()).collect());
            }
        }
    }
    let ways = ["(what) (is) (the) (weighted) average|mean|avg (of) * (,) (and) (with) (the) weights|weight|weighted|weighing (of|are|is|by|with|as) *", "weights|weight * (,) (and) values|value *"];
    let c = ways.iter().flat_map(|p| fits(t, p)).next()?;
    let turned = t.starts_with("weight") && t.contains("value");
    // "Weights 1, 4 and values 10, 20 average"
    let c: Vec<&str> = c.into_iter().map(|c| [" weighted average", " average", " mean"].iter().find_map(|w| c.strip_suffix(w)).unwrap_or(c).trim_end_matches([',', ' '])).collect();
    let (v, w) = if turned { (c[1], c[0]) } else { (c[0], c[1]) };
    let w = w.trim_end_matches(" respectively").replace(':', " ");
    if let (Some(v), Some(w)) = (list(v), list(&w)) { return done(v, w) }
    // The weights are none of the values, and nobody may take the mean of all of them
    (crate::words::has_word(t, &["weights"]) && crate::words::has_word(t, &["values"])).then(|| Err("Which numbers are the weights? Ask as in \"average of 80 and 90 with weights 2 and 3\".".into()))
}
/// "Average of 4 numbers 5, 7, 9": is the 4 one of them, or is one missing?
fn counted(t: &str) -> Option<Heard> {
    let c = fits(t, "* of (the|these) # numbers|values|scores|observations|measurements (:) *").into_iter().next()?;
    let n = number(c[1])?;
    let v = list(c[2]).filter(|v| v.len() > 1 && n != Rat::from(v.len() as i64))?;
    Some(Err(format!("The question speaks of {} numbers, and here are {}. Write only the numbers, as in \"{} of {}\".", c[1], v.len(), c[0], v.join(", "))))
}
fn percentile(t: &str) -> Option<Heard> {
    let c = fits(t, "(what) (is) (the) percentile # of|for|in *").into_iter().chain(fits(t, "(what) (is) (the) # percentile of|for|in *")).find(|c| number(c[0].trim_end_matches('%').trim_start_matches('p')).is_some())?;
    let (p, v) = (c[0].trim_end_matches('%').trim_start_matches('p'), list(c[1]).filter(|v| v.len() > 1)?);
    let n = number(p)?;
    if n > Rat::from(100) { return Some(Err("A percentile lies between 0 and 100: the 90th percentile has 90 percent of the values below it.".into())) }
    // "Percentile 25 in 10, 25, 40" can ask where the 25 stands
    if t.contains(" in ") && !t.contains(" of ") && v.iter().any(|x| number(x) == Some(n.clone())) {
        return Some(Err(format!("This can ask two things: \"{}\" is the value below which {p} percent of the numbers lie, and \"percentile rank of {p} in {}\" is where {p} stands among them.", format!("{} percentile of {}", th(p), v.join(", ")), v.join(", "))));
    }
    yes(format!("{} percentile of {}", th(p), v.join(", ")), "")
}
fn th(n: &str) -> String {
    let end = match n.as_bytes() { _ if n.contains('.') => "th", [.., b'1', _] => "th", [.., b'1'] => "st", [.., b'2'] => "nd", [.., b'3'] => "rd", _ => "th" };
    format!("{n}{end}")
}

// ---------- shops, maps and roads ----------
/// "I pay with 50 for 38.25, how much change"
fn paid(t: &str) -> Option<Heard> {
    if !crate::words::has_word(t, &["change"]) { return None }
    let sum = |x: &str| { let w: Vec<&str> = x.split(' ').collect(); number(w[0].trim_start_matches(['$', '€', '£'])).is_some() && (w.len() == 1 || w.len() == 2 && coin(w[1]).is_some()) };
    let end = "(,) (and) (what) (how) (much) (is) (the|my) change (do|will|should) (i|we) (get|receive) (back)";
    let first = ["(if) (i|we) (you) pay|paid|give|gave|hand|handed (over) (with) # for # ", "(if) (i|we) (you) pay|paid|buy|bought (for) # with # "];
    for (k, p) in first.iter().enumerate() {
        if let Some(c) = fits(t, &format!("{p}{end}")).into_iter().find(|c| sum(c[0]) && sum(c[1])) {
            let (given, price) = if k == 0 { (c[0], c[1]) } else { (c[1], c[0]) };
            return yes(format!("change from {given} for {price}"), "");
        }
    }
    None
}
/// "map scale 1:25000, 6.4 cm is how far"
fn mapped(t: &str) -> Option<Heard> {
    let ways = ["(on|with|at) (a|the) (map) scale|map (of|is|with|at) (scale) (of) # (,) (a|the) (map) (distance) (of) # (on|the|a|map) (on) (the) (map) is|are|means|equals|measures (how) (far|long|much|what) (in-reality|in-nature|really|away|distance)", "# on (a|the) # (scale) map (is) (how) (far) (in-reality|in-nature|really)", "# on (a|the) (scale) map (of|with|at) (a|the) (scale) (of) # (is) (how) (far) (in-reality|in-nature|really)", "how far|long is # on (a|the) # (scale) map", "how far|long is # on (a|the) map (of|with|at) (a|the) (scale) (of) #"];
    let (map, scale) = ways.iter().flat_map(|p| fits(t, p)).find_map(|c| {
        let (s, m) = if c[0].starts_with("1:") { (c[0], c[1]) } else { (c[1], c[0]) };
        // 1:50,000 and 1:50.000 are 50000, and 1:2.5 is no map
        let n = s.strip_prefix("1:").filter(|n| n.split([',', '.']).skip(1).all(|p| p.len() == 3)).map(|n| n.replace([',', '.'], "")).filter(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))?;
        let (v, u) = m.split_once(' ')?;
        (number(v).is_some() && matches!(u, "mm" | "cm" | "inch" | "inches" | "centimeters" | "centimetres" | "millimeters" | "millimetres")).then(|| (m.to_string(), n))
    })?;
    let far = scale.len() > 4;
    yes(format!("{map} * {scale} in {}", match (map.contains("inch"), far) { (true, true) => "miles", (true, _) => "feet", (_, true) => "km", _ => "m" }), format!("On the map everything is {scale} times smaller"))
}
/// "30 mpg us in l per 100 km" and "15 km/l in l/100km": the more of the one, the less of the other.
fn fuel(t: &str) -> Option<Heard> {
    const GOES: &str = "mpg|miles-per-gallon";
    const PER: [&str; 2] = ["l/100km|l/100", "l|litre|litres|liter|liters per|/ 100 km|kilometres|kilometers"];
    for per in PER {
        for gallon in [format!("(what) (is) (convert) # uk|imperial|us {GOES} in|to|into {per} (km)"), format!("(what) (is) (convert) # {GOES} (uk|imperial|us) in|to|into {per} (km)")] {
            if let Some(c) = fits(t, &gallon).into_iter().find(|c| number(c[0]).is_some()) {
                let which = if crate::words::has_word(t, &["uk", "imperial"]) { " uk" } else if crate::words::has_word(t, &["us"]) { " us" } else { "" };
                return yes(format!("{} miles per gallon{which} in l/100km", c[0]), "");
            }
        }
        if let Some(c) = fits(t, &format!("(what) (is) (convert) # km/l|km-per-litre|km-per-liter|km-per-l in|to|into {per} (km)")).into_iter().find(|c| number(c[0]).is_some_and(|n| !n.is_zero())) {
            return yes(format!("100 km / ({} km/l) in litres", c[0]), "This is what 100 km take");
        }
        if let Some(c) = fits(t, &format!("(what) (is) (convert) # {per} (km) in|to|into km/l|km-per-litre|km-per-liter|km-per-l")).into_iter().find(|c| number(c[0]).is_some_and(|n| !n.is_zero())) {
            return yes(format!("100 km / ({} l) in km/l", c[0]), "");
        }
    }
    None
}
/// Of a round pizza the width is given, and what is eaten is its area.
fn pizzas(t: &str) -> Option<Heard> {
    if !crate::words::has_word(t, &["pizza", "pizzas"]) || !t.contains(" or ") && !t.contains(" vs ") { return None }
    let t = t.replace(" vs ", " or ").replace([',', ':'], " ").split_whitespace().collect::<Vec<_>>().join(" ");
    // "Two pizzas, 30 cm for 9 or 40 cm for 14" says that there are two, "two 20 cm pizzas for 9" what one pays for
    let w: Vec<&str> = t.split(' ').collect();
    if w.windows(2).any(|w| is(w[0], "two three four five six 2x 3x 4x") && w[1].starts_with(|c: char| c.is_ascii_digit())) {
        return Some(Err("Here one pizza is compared with one other. Of several, give the price of one.".into()));
    }
    let sides: Vec<&str> = t.split(" or ").collect();
    let one = |s: &str| -> Option<(Rat, bool, Rat, String)> {
        let w: Vec<&str> = s.split(' ').filter(|w| !is(w, "which what is the a an one two better cheaper best cheapest buy deal value pizza pizzas round diameter wide costs cost costing priced at for in more of offer worth i should get me")).collect();
        let (d, u, p, coin) = match w[..] { [d, u, p] => (d, u, p, ""), [d, u, p, c] if self::coin(c).is_some() => (d, u, p, c), [du, p] => { let k = du.find(|c: char| c.is_alphabetic())?; (&du[..k], &du[k..], p, "") } _ => return None };
        let inch = match u { "cm" => false, "inch" | "inches" | "\"" | "in" => true, _ => return None };
        Some((number(d)?, inch, number(p.trim_start_matches(['$', '€', '£']))?, format!("{p} {coin}").trim().into()))
    };
    let v: Vec<_> = sides.iter().map(|s| one(s)).collect::<Option<_>>().filter(|v: &Vec<_>| v.len() == 2 && v[0].1 == v[1].1)?;
    let area = |d: &Rat| std::f64::consts::PI / 4.0 * d.to_f64() * d.to_f64();
    let u = if v[0].1 { "in^2" } else { "cm^2" };
    let share = |x: &(Rat, bool, Rat, String)| &(&x.0 * &x.0) / &x.2;
    if v.iter().any(|x| x.0.is_zero() || x.2.is_zero()) { return None }
    let note = "Round pizzas are compared by their area, which is π/4 times the width times itself";
    if share(&v[0]) == share(&v[1]) {
        let sq = |x: &(Rat, bool, Rat, String)| format!("{}^2/{}", crate::numbers::plain(&x.0), crate::numbers::plain(&x.2));
        return yes(format!("{} = {}", sq(&v[0]), sq(&v[1])), format!("{note}. Both give the same area for the money: the width times itself, divided by the price, is equal"));
    }
    yes(format!("better buy {:.4} {u} for {} or {:.4} {u} for {}", area(&v[0].0), v[0].3, area(&v[1].0), v[1].3), note)
}

// ---------- two moments ----------
const MONTHS: [&str; 12] = ["january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december"];
fn moments(t: &str) -> Option<Heard> {
    let ways = ["(how) (many) (what) (is) (the) (number) (of) hours|minutes|days|time|seconds (are|is) (there) (it) between * and *", "(how) (many) (what) (is) (the) (number) (of) hours|minutes|days|time|seconds (are|is) (there) (it) from * to|until|till *", "how long (is|was) (it) (between) (from) * to|until|till|and *"];
    let ((from, a), (to, b)) = ways.iter().flat_map(|p| fits(t, p)).find_map(|c| Some((at(c[0])?, at(c[1])?)))?;
    let (Some(a), Some(b)) = (a, b) else { return Some(Err("One of these moments does not exist: a day of the calendar and a time from 0:00 to 23:59 are needed.".into())) };
    let days = b.0 - a.0;
    if days == 0 && b.1 == a.1 { return None }
    if (days, b.1) < (0, a.1) && days <= 0 { return Some(Err(format!("The second moment, {to}, lies before the first, {from}. Turn them round."))) }
    let u = ["minutes", "seconds", "days"].into_iter().find(|u| crate::words::has_word(t, &[u])).unwrap_or("hours");
    let clock = |m: i64| format!("{} h + {} min", m / 60, m % 60);
    if days == 0 { return yes(format!("{} - ({}) in {u}", clock(b.1), clock(a.1)), "Both moments are on one day, on which no clock was put forward or back") }
    yes(format!("{days} * 24 h + {} - ({}) in {u}", clock(b.1), clock(a.1)), format!("From the first day to the second it is {days} {}, and no clock was put forward or back in between", if days == 1 { "day" } else { "days" }))
}
/// The words themselves, and the day and the minutes since midnight if there is such a moment
type Moment = (String, Option<(i64, i64)>);
/// `3 march 2025 14:00`, `2025-03-05 9:30 pm`
fn at(t: &str) -> Option<Moment> {
    let clean = t.replace(',', " ").replace(" at ", " ").replace(" o'clock", ":00");
    let mut w: Vec<&str> = clean.split_whitespace().collect();
    let half = match w.last()? { &"am" | &"a.m" => Some(0), &"pm" | &"p.m" => Some(12), _ => None };
    if half.is_some() { w.pop(); }
    let last = w.pop()?;
    let (last, half) = last.strip_suffix("am").map(|l| (l, Some(0))).or(last.strip_suffix("pm").map(|l| (l, Some(12)))).unwrap_or((last, half));
    let (h, m) = last.split_once(':').or(half.map(|_| (last, "0")))?;
    let (h, m): (i64, i64) = (h.parse().ok()?, m.parse().ok()?);
    let time = match half { Some(p) if (1..=12).contains(&h) && m < 60 => Some((h % 12 + p) * 60 + m), None if h < 24 && m < 60 => Some(h * 60 + m), _ => None };
    let month = |w: &str| MONTHS.iter().position(|x| *x == w || w.len() > 2 && x.starts_with(w)).map(|k| k as i64 + 1);
    let num = |w: &str| w.trim_end_matches("st").trim_end_matches("nd").trim_end_matches("rd").trim_end_matches("th").parse::<i64>().ok();
    let (y, mo, d) = match w[..] {
        [one] => { let v: Vec<i64> = one.split('-').map(|x| x.parse().ok()).collect::<Option<_>>()?; match v[..] { [y, m, d] if y > 999 => (y, m, d), _ => return None } }
        [a, b, y] => { let y = num(y).filter(|y| *y > 999)?; if let Some(m) = month(b) { (y, m, num(a)?) } else { (y, month(a)?, num(b)?) } }
        _ => return None,
    };
    let long = match mo { 2 => 28 + (y % 4 == 0 && (y % 100 != 0 || y % 400 == 0)) as i64, 4 | 6 | 9 | 11 => 30, _ => 31 };
    let day = ((1..=12).contains(&mo) && (1..=long).contains(&d)).then(|| crate::day_number(y as i32, mo as u8, d as u8));
    Some((t.trim().into(), day.zip(time)))
}

// ---------- names that are no words ----------
fn names(t: &str) -> Vec<&str> {
    t.split([',', ';']).flat_map(|p| p.split(" and ")).map(|p| p.trim().trim_start_matches("and ").trim()).filter(|p| !p.is_empty()).collect()
}
fn big(n: &str) -> String {
    n.split(' ').map(|w| if w == "the" { w.into() } else { crate::found::capital(w) }).collect::<Vec<_>>().join(" ")
}
/// The shortest round through towns as the crow flies is worked out by areas/graphs, and no rule here may take it. A route is
/// no round: it need not come back to where it began, and then it is shorter.
fn round(t: &str) -> bool {
    t.contains("shortest") && ["round trip", "round-trip", "roundtrip", "round route", "tour", "loop"].iter().any(|w| t.contains(w))
}
/// "Shortest round trip through Paris, Rome, Vienna" asks for a way and not for the word with the fewest letters.
fn tour(t: &str) -> Option<Heard> {
    let way = "round-trip|roundtrip|route|tour|trip|path|way|loop|drive|journey|flight";
    let c = [format!("(what) (is) (the) (find) (plan) (me) (a|the) shortest|fastest|quickest|best {way} (that) (goes|going) (starting) (through|visiting|via|between|of|for|from|visits|to|over) *"), format!("(what) (is) (the) (a|the) round-trip|roundtrip (through|visiting|via|between|of|from|over) *")].iter().flat_map(|p| fits(t, p)).find(|c| names(c[0]).len() > 2 && ![" to ", " in ", " with "].iter().any(|w| c[0].contains(w)) && !c[0].contains(|c: char| c.is_ascii_digit() || matches!(c, '>' | '(' | ':' | '='))  && names(c[0]).iter().all(|n| n.chars().filter(|c| c.is_alphabetic()).count() > 1))?;
    if round(t) { return None }
    let v = names(c[0]);
    let (a, b) = (big(v[0]), big(v[1]));
    Some(Err(format!("Does the way come back to where it began? Quod does not plan roads, and it does not plan a tour through several places that ends somewhere else. In straight lines it knows \"shortest round trip through {}\" and \"distance from {a} to {b}\", and where the distances are given \"shortest tour a-b 4, b-c 8, a-c 5\".", v.iter().map(|n| big(n)).collect::<Vec<_>>().join(", "))))
}
/// "Longest of Rhine, Nile, Danube" asks for the river and not for the word with the most letters.
fn longest(t: &str) -> Option<Heard> {
    if round(t) { return None }
    let c = fits(t, "(which|what) (one) (is) (the) longest|shortest (one) (of|among|from|between|in|out-of) (the|these) (*) :|,|of|among *").into_iter().next().map(|c| c[1]).or_else(|| fits(t, "(which|what) (one) (is) (the) longest|shortest (one) (of|among|out-of|in|between) (the|these) *").into_iter().map(|c| c[0]).next()).or_else(|| fits(t, "which|what (one) is (the) longest|shortest *").into_iter().map(|c| c[0]).next())?;
    let v: Vec<String> = names(c).into_iter().map(big).collect();
    // Of words and texts the letters are counted, and measures are compared as such
    let spoken = crate::words::has_word(t, &["word", "words", "name", "names", "text", "texts", "string", "strings", "entry", "letters", "spelled", "spelling", "row", "side", "path", "run", "common"]);
    if spoken || v.len() < 2 || t.contains(|c: char| c.is_ascii_digit() || matches!(c, '\'' | '(' | '=')) || !v.iter().all(|n| n.split(' ').count() < 5 && n.chars().filter(|c| c.is_alphabetic()).count() > 1) { return None }
    let most = if t.contains("longest") { "longest" } else { "shortest" };
    let than = if t.contains("longest") { "longer" } else { "shorter" };
    Some(Err(format!("Is the thing meant or its name? Two rivers, bridges or tunnels are compared by \"which is {than}, {} or {}\", and the letters of the names by \"{most} word of {}\".", v[0], v[1], v.join(", "))))
}

// ---------- as much of one thing for so much of another ----------
const MAKES: &str = "make makes made give gives yield yields produce produces serve serves feed feeds cover covers fill fills bake bakes build builds";
const NEEDS: &str = "need needs require requires use uses take takes contain contains hold holds have has weigh weighs";
/// Words of a question that carry it and name nothing
const CARRY: &str = "do does did can could will would should shall is are was i we you it they one get got make makes made bake need needs needed required require requires use uses used take takes give gives yield yields produce serve serves feed feeds cover covers fill fills buy have has hold holds contain contains for from with of to the a an then and so if me my be there necessary weigh weighs build builds come out";
const FIRM: &str = "rope ribbon cable wire cloth fabric pipe string yarn wood thread tape";
struct Side<'a> {
    typed: &'a str,
    unit: Option<Unit>,
    /// The unit as it was written, and what is counted or measured
    of: String,
    noun: Vec<&'a str>,
}
/// `3 eggs`, `250 g of flour`, `2 cups flour`
fn side<'a>(w: &[&'a str]) -> Option<Side<'a>> {
    let (first, rest) = w.split_first()?;
    let typed = if matches!(*first, "a" | "an" | "one") { "1" } else { number(first).filter(|n| !n.is_zero()).map(|_| *first)? };
    if rest.is_empty() || rest.iter().any(|w| w.starts_with(|c: char| c.is_ascii_digit()) || is(w, MAKES) || is(w, NEEDS)) { return None }
    let known = (1..=rest.len().min(3)).rev().find_map(|k| Some((k, rest[..k].join(" "))).filter(|(_, u)| u.len() > 0 && unit::unit(u).is_some_and(|v| v.dim.iter().any(|d| *d != 0) && v.coin.is_none())));
    let of = known.as_ref().map_or(String::new(), |k| k.1.clone());
    let unit = unit::unit(&of).filter(|_| !of.is_empty());
    let tail = &rest[known.map_or(0, |k| k.0)..];
    let long = unit.as_ref().is_some_and(|u| Some(u.dim) == unit::unit("m").map(|m| m.dim));
    let noun: Vec<&str> = tail.iter().copied().filter(|w| !is(w, "of the a an")).collect();
    // A 30 cm pizza is no length of pizza
    if long && !noun.is_empty() && tail[0] != "of" && !noun.iter().all(|w| is(stem(w), FIRM)) || noun.len() > 3 { return None }
    Some(Side { typed, unit, of, noun })
}
impl Side<'_> {
    /// Is this what these words name: flour, grams of flour, or grams?
    fn is(&self, w: &[&str]) -> bool {
        let w: Vec<&str> = w.iter().copied().filter(|w| !is(w, "of the a an more")).collect();
        let named = |w: &[&str]| !w.is_empty() && w.iter().all(|x| self.noun.iter().any(|n| stem(n) == stem(x)));
        let unit = |w: &[&str]| !w.is_empty() && self.unit.as_ref().zip(unit::unit(&w.join(" "))).is_some_and(|(a, b)| a.dim == b.dim && b.coin.is_none());
        named(&w) || unit(&w) || (1..w.len()).any(|k| unit(&w[..k]) && named(&w[k..]))
    }
    fn says(&self) -> String {
        [&[self.typed, &self.of][..], &self.noun[..]].concat().into_iter().filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
    }
    fn amount(&self) -> String {
        format!("{} {}", self.typed, self.of).trim().into()
    }
}
fn time(u: &Unit) -> bool {
    unit::unit("s").is_some_and(|s| s.dim == u.dim)
}
/// The first number and what it is, and the second: "3 eggs make 12 pancakes", "for 12 pancakes you need 3 eggs", "3 eggs for 12 pancakes".
/// What goes in comes first.
fn told<'a>(s: &[&'a str]) -> Option<(Side<'a>, Side<'a>)> {
    let cut = |s: &[&str], w: &str| s.iter().position(|x| is(x, w));
    let s = match s { ["if" | "when" | "suppose" | "say", r @ ..] => r, s => s };
    let s = match s { ["it", "takes" | "needs", r @ ..] | ["i" | "you" | "we" | "one", "need" | "needs" | "use" | "uses" | "take" | "takes", r @ ..] => {
        let k = cut(r, "for to")?;
        let b = if r[k] == "to" { &r[k + 2..] } else { &r[k + 1..] };
        if r[k] == "to" && !r.get(k + 1).is_some_and(|w| is(w, MAKES) || *w == "get") { return None }
        return Some((side(&r[..k])?, side(b)?));
    } s => s };
    if let ["for", r @ ..] = s {
        let k = r.windows(2).position(|w| is(w[0], "i you we one") && is(w[1], "need needs use uses take takes"))?;
        return Some((side(&r[k + 2..])?, side(&r[..k])?));
    }
    if let Some(k) = cut(s, MAKES).or_else(|| cut(s, NEEDS)) {
        let goes_in = is(s[k], MAKES);
        let (a, b) = (side(&s[..k])?, side(&s[k + 1..])?);
        return Some(if goes_in { (a, b) } else { (b, a) });
    }
    if let Some(k) = s.windows(3).position(|w| is(w[0], "is are") && w[1] == "enough" && w[2] == "for") {
        return Some((side(&s[..k])?, side(&s[k + 3..])?));
    }
    let k = cut(s, "for")?;
    Some((side(&s[..k])?, side(&s[k + 1..])?))
}
/// "3 eggs make 12 pancakes, how many eggs for 40": what is asked for is what the question names, and never what stands last.
fn three(t: &str) -> Option<Heard> {
    let text = t.replace(". ", " | ").replace("; ", " | ").replace(", ", " | ").replace("? ", " | ");
    let w: Vec<&str> = text.split_whitespace().collect();
    let k = w.iter().position(|x| *x == "|").or_else(|| w.iter().position(|x| *x == "how"))?;
    let (s, q) = (&w[..k], &w[k..]);
    let q: Vec<&str> = q.iter().copied().filter(|x| *x != "|").skip_while(|x| is(x, "then and so")).collect();
    let (a, b) = told(s)?;
    if s.iter().filter(|x| x.starts_with(|c: char| c.is_ascii_digit())).count() + s.iter().filter(|x| **x == "one").count().min(1) > 2 { return None }
    // More people need less time, and shirts dry side by side
    if [&a, &b].iter().any(|x| x.unit.as_ref().is_some_and(time)) || a.is(&b.noun) && a.unit.is_none() && b.unit.is_none() { return None }
    // The question has one number
    let at = q.iter().position(|x| number(x).is_some()).filter(|k| q.iter().skip(k + 1).all(|x| number(x).is_none()))?;
    let (before, after) = (&q[..at], &q[at + 1..]);
    let how = |w: &[&str]| w.windows(2).position(|p| p[0] == "how" && is(p[1], "many much"));
    let (many, thing, mut rest): (Option<&str>, Vec<&str>, Vec<&str>) = match (how(before), how(after)) {
        (Some(k), None) => { let v = &before[k + 2..]; let n = v.iter().take_while(|w| !is(w, CARRY) || **w == "of").count(); (Some(before[k + 1]), v[..n].to_vec(), [&before[..k], &v[n..]].concat()) }
        // 40 pancakes need how many eggs
        (None, Some(k)) => { let v = &after[k + 2..]; let n = v.iter().take_while(|w| !is(w, CARRY) || **w == "of").count(); (Some(after[k + 1]), v[..n].to_vec(), [before, &v[n..]].concat()) }
        // Eggs for 40; and for 40
        (None, None) => { let n = before.iter().take_while(|w| !is(w, CARRY)).count(); (None, before[..n].to_vec(), before[n..].to_vec()) }
        _ => return None,
    };
    let after = how(after).map_or(after, |k| &after[..k]);
    let n = after.iter().take_while(|w| !is(w, CARRY) || **w == "of").count();
    let (what, tail) = after.split_at(n);
    rest.extend(tail);
    if !rest.iter().all(|w| is(w, CARRY)) || many.is_none() && thing.is_empty() { return None }
    let new = q[at];
    let given = |x: &Side, y: &Side| what.is_empty() || y.is(what) && !x.is(what);
    let (x, y) = match (thing.is_empty(), a.is(&thing), b.is(&thing)) {
        (false, true, true) => return back(&a, &b, new),
        (false, true, false) => (&a, &b),
        (false, false, true) => (&b, &a),
        (false, false, false) => return None,
        _ if !what.is_empty() => match (a.is(what), b.is(what)) { (true, false) => (&b, &a), (false, true) => (&a, &b), (true, true) => return back(&a, &b, new), _ => return None },
        // A number alone counts, and what is measured is what is asked for
        _ => match (&a.unit, &b.unit) { (Some(_), None) if many == Some("much") => (&a, &b), (None, Some(_)) if many == Some("much") => (&b, &a), _ => return back(&a, &b, new) },
    };
    if !given(x, y) { return None }
    // Forty of these, or a kilogram of them
    let own = |k: usize| what.get(..k).map(|w| w.join(" ")).filter(|u| !u.is_empty() && y.unit.as_ref().zip(unit::unit(u)).is_some_and(|(a, b)| a.dim == b.dim));
    let u = (1..=what.len()).rev().find_map(own);
    let below = if y.unit.is_none() { y.typed.to_string() } else { y.amount() };
    let above = match (&y.unit, &u) { (None, _) => new.to_string(), (_, Some(u)) => format!("{new} {u}"), (Some(_), None) => format!("{new} {}", y.of) };
    let wanted = (1..=thing.len()).rev().find_map(|k| Some(thing[..k].join(" ")).filter(|u| x.unit.as_ref().zip(unit::unit(u)).is_some_and(|(a, b)| a.dim == b.dim)));
    let into = wanted.filter(|u| *u != x.of).map_or(String::new(), |u| format!(" in {u}"));
    let ask = if x.noun.is_empty() { x.of.clone() } else { x.noun.join(" ") };
    let of = if y.noun.is_empty() || y.unit.is_some() && what.is_empty() { above.clone() } else { format!("{above} {}", y.noun.join(" ")) };
    let size = |n: &str, u: &str| Some(&number(n)? * &unit::unit(u).map_or(Rat::from(1), |u| u.factor));
    let whole = x.unit.is_some() || size(new, u.as_deref().unwrap_or(&y.of)).zip(size(y.typed, &y.of)).zip(number(x.typed)).is_some_and(|((n, d), t)| (&(&t * &n) / &d).is_int());
    // Rolls, tins and bags are bought whole, and the reader of stories knows how many are enough
    if !whole && x.typed == "1" { return None }
    // Nor does anybody sell 3.43 gallons of paint
    if q.contains(&"buy") && x.unit.as_ref().is_some_and(|x| unit::unit("litre").is_some_and(|l| l.dim == x.dim)) { return None }
    let round = if whole { "" } else { ". What is counted comes in whole numbers, and this is not one: round it as it makes sense" };
    yes(format!("{} * ({above}) / ({below}){into}", x.amount()), format!("{} and {} go together, and what is asked for is {ask} for {of}. The same rate was taken all the time{round}", a.says(), b.says()))
}
fn back(a: &Side, b: &Side, n: &str) -> Option<Heard> {
    let name = |x: &Side| if x.noun.is_empty() { x.of.clone() } else { x.noun.join(" ") };
    Some(Err(format!("Which of the two is asked for? Say \"how many {x} for {n} {y}\" or \"how many {y} for {n} {x}\".", x = name(a), y = name(b))))
}

// ---------- a guess is no grade ----------
/// The words of `from` for which the question `made` from it has no place.
pub fn left(from: &str, made: &str) -> Vec<String> {
    let words = |t: &str| -> Option<Vec<String>> {
        let v: Vec<Vec<String>> = crate::said::ways(t, made).into_iter().chain(crate::late::ways(t, made)).collect();
        // Where one wording has a place for all of them, nothing was left out
        v.iter().find(|w| w.is_empty()).or(v.first()).cloned()
    };
    let near = [crate::plainly::polite(from), from].into_iter().find_map(words);
    near.or_else(|| crate::plainly::others(from).iter().find_map(|t| words(t))).unwrap_or_default()
}
/// "How many litres" is answered in litres, or in something else that holds water, and never in metres.
fn crossed(p: &Page) -> Option<String> {
    let a = p.answer.as_ref().filter(|a| a.lines.len() == 1)?;
    let low = p.query.to_lowercase();
    let w: Vec<&str> = low.strip_prefix("how many ")?.split(' ').map(|w| w.trim_end_matches(['?', ',', '.'])).collect();
    let asked = (1..=w.len().min(3)).rev().find_map(|n| unit::unit(&w[..n].join(" ")).filter(|u| u.coin.is_none() && u.dim.iter().any(|d| *d != 0)).map(|u| (n, u)))?;
    // "How many pounds" is about money as well, and "how many litres per 100 km" about a rate
    if matches!(w[0], "pound" | "pounds" | "points" | "point" | "stone" | "a" | "in" | "times" | "cup" | "cups" | "feet" | "hands") || w.get(asked.0).is_some_and(|w| matches!(*w, "per" | "a" | "an" | "each" | "every" | "of") || w.starts_with('/')) { return None }
    let text = &a.lines[0].text;
    let shown = a.unit.clone().or_else(|| text.trim_start_matches(['≈', ' ']).split_once(' ').filter(|(n, _)| Rat::parse(&n.replace(',', "")).is_some()).map(|x| x.1.to_string()))?;
    let u = unit::unit(&shown).filter(|u| u.dim.iter().any(|d| *d != 0) && u.coin.is_none())?;
    let name = w[..asked.0].join(" ");
    (u.dim != asked.1.dim && !shown.contains(w[0].trim_end_matches('s'))).then(|| format!("The question is how many {name}, and what was worked out from it is in {shown}: {text}. That is an answer to something else. What is missing here, or said in a way that was not understood, is how the two go together"))
}
/// The grade is about the arithmetic. Where a word was replaced by another one or not used at all, nobody knows whether this was the
/// question, so the answer stays without a grade and the page says why.
pub fn honest(p: &mut Page) {
    if let Some(m) = crossed(p) {
        *p = Page { problem: Some(Problem { message: m, word: None, nearest: vec![] }), ..Page::of(&p.query) };
        return;
    }
    let guess = p.reading.corrected.iter().any(|(a, b)| !crate::words::sure(a, b)) || !p.reading.left.is_empty();
    // That only one of two readers understood a story says more about it
    let Some(a) = p.answer.as_mut().filter(|a| guess && a.reason != crate::told::ONE) else { return };
    const WHY: &str = "The question was guessed, so its answer has no grade";
    (a.grade, a.reason) = (Grade::NO_CLAIM, WHY.into());
    uncertain(p);
}
/// A story, or a statement with numbers and a question after it: "5 km in 25 minutes, how long for 8 miles"
pub(crate) fn tells(t: &str) -> bool {
    let low = crate::story::digits(&t.to_lowercase());
    let sentences = low.split_inclusive(['.', '?', '!', '\n']).fold(vec![String::new()], |mut v, s| {
        if v.last().is_some_and(|l| l.split_whitespace().count() > 1 && l.ends_with(['.', '?', '!', '\n']) && !l.ends_with("..")) && s.starts_with(char::is_whitespace) { v.push(String::new()) }
        if let Some(l) = v.last_mut() { l.push_str(s) }
        v
    }).into_iter().filter(|s| s.split_whitespace().count() > 1).count();
    let numbers = low.split(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | ','))).filter(|w| w.contains(|c: char| c.is_ascii_digit())).count();
    numbers > 0 && sentences > 1 || numbers > 1 && crate::rates::split(&low).is_some_and(|(told, _)| !told.is_empty())
}
/// Rates and the last wordings have lists of words of their own, and a word that says something else than they think may be on
/// them. So a story that one of them turned into the question `made` keeps its grade only if the reader that accounts for all words
/// of a story comes to the same number, or if each word had its place in the pattern.
pub fn by_pattern(text: &str, made: &str, p: &mut Page) {
    if p.answer.is_none() || !tells(text) { return }
    let Some(a) = p.answer.as_mut() else { return };
    let sure = match crate::tally::read(text) { crate::tally::Heard::Tale(t) => a.value.as_ref().is_some_and(|v| equal(v, a.unit.as_deref().unwrap_or(""), &t.value, &t.unit)), _ => false };
    if sure || !a.grade.is_badge() || placed(text, made) { return }
    (a.grade, a.reason) = (Grade::NO_CLAIM, "This story was read by a pattern that does not account for every word of it, so its answer has no grade".into());
    uncertain(p);
}
/// The unrounded form of a result without a grade has none either
fn uncertain(p: &mut Page) {
    for c in p.cards.iter_mut().filter(|c| c.id == "exactly") { if let crate::page::Body::Rows(v) = &mut c.body { v.iter_mut().for_each(|r| r.grade = Grade::NO_CLAIM) } }
}
/// With a word that does not exist in the place of another one, the story should not be understood any more, or be another question.
/// Where the same question comes out, nobody has listened to this word. That is fine only for a word that says nothing and for a name that stands where names do.
fn placed(text: &str, made: &str) -> bool {
    let same = |t: &str| crate::turned(t).iter().chain(&crate::claimed(t)).chain(&read(t).said()).any(|q| q.text == made) || crate::late(t).iter().any(|q| q.text == made);
    let w: Vec<&str> = text.split_whitespace().collect();
    w.len() < 80 && same(text) && w.iter().enumerate().all(|(k, x)| {
        let bare = x.trim_matches(|c: char| !c.is_alphanumeric());
        if bare.is_empty() || !bare.chars().all(|c| c.is_alphabetic() || matches!(c, '-' | '\'')) { return true }
        let odd = format!("{}{}", if bare.starts_with(char::is_uppercase) { "Zorp" } else { "zorp" }, if bare.ends_with('s') { "s" } else { "" });
        let other: Vec<String> = w.iter().enumerate().map(|(j, y)| if j == k { y.replacen(bare, &odd, 1) } else { y.to_string() }).collect();
        crate::tally::by_place(&w, k) || !same(&other.join(" "))
    })
}
/// The same amount, whatever unit it is written in
fn equal(v: &quod_expr::Expr, of: &str, n: &Rat, u: &str) -> bool {
    let size = |u: &str| unit::unit(u).filter(|u| u.coin.is_none() && u.zero.is_zero() && u.pi == 0 && u.root == 1);
    let whole = |n: Rat, u: &str| match size(u) { Some(x) => (n * x.factor, Some(x.dim)), None => (n, None) };
    let (x, own) = match v.args_of("Quantity") { Some([x, u]) => (x.as_rat(), u.as_str().unwrap_or("").to_string()), _ => (v.as_rat(), of.to_string()) };
    let Some(x) = x else { return false };
    let (a, b) = (whole(x, &own), whole(n.clone(), u));
    a.0 == b.0 && (a.1 == b.1 || own.is_empty())
}
/// A word of the question that an answer has as a factor, as in "degrees*in*Pi/6": nobody multiplies by a word that only stands
/// beside something else. With a sign beside it, in an equation, or between the brackets of a call, it is a name that somebody gave.
pub fn lettered(text: &str, p: &Page) -> Option<String> {
    let a = p.answer.as_ref()?;
    if text.contains(['=', '"', '<', '\n']) { return None }
    let says = a.lines.iter().map(|l| l.text.as_str()).chain([p.reading.text.as_str()]);
    let factor = |t: &str, w: &str| t.match_indices(w).any(|(k, _)| {
        let (l, r) = (&t[..k], &t[k + w.len()..]);
        !l.ends_with(char::is_alphanumeric) && !r.starts_with(char::is_alphanumeric) && (l.ends_with('*') || r.starts_with('*'))
    });
    let says: Vec<&str> = says.filter(|t| t.contains('*')).collect();
    let mut depth = 0;
    let outside: String = text.chars().map(|c| {
        if c == ']' { depth -= 1 }
        let shown = if depth > 0 { ' ' } else { c };
        if c == '[' { depth += 1 }
        shown
    }).collect();
    let w: Vec<&str> = outside.split_whitespace().collect();
    const GREEK: &str = "alpha beta gamma delta epsilon zeta eta theta iota kappa lambda mu nu xi rho sigma tau phi chi psi omega pi";
    w.iter().enumerate().map(|(k, x)| (k, x.trim_end_matches(['?', '.', ',']))).find(|(k, x)| {
        let beside = |o: Option<&&str>, first: bool| o.is_some_and(|o| { let c = if first { o.chars().next() } else { o.chars().last() }; c.is_some_and(|c| c.is_alphabetic() || matches!(c, '(' | ')' | ']') || first && c.is_ascii_digit()) });
        x.len() > 1 && x.chars().all(|c| c.is_ascii_lowercase()) && !is(x, GREEK) && (unit::unit(x).is_none() || is(x, "in degree degrees")) && (beside(k.checked_sub(1).and_then(|k| w.get(k)), false) || beside(w.get(k + 1), true)) && says.iter().any(|t| factor(t, x))
    }).map(|x| x.1.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn asked(t: &str) -> String {
        match read(t) { Turn::To(q) => q.text, Turn::Stop(m) => format!("? {m}"), Turn::No => "-".into() }
    }
    /// A word that says nothing or was asked for by the pattern keeps the grade, one that nobody listened to takes it away.
    #[test]
    fn a_pattern_has_a_place_for_each_word() {
        let made = |t: &str| crate::claimed(t).or_else(|| crate::turned(t)).or_else(|| read(t).said()).map(|q| q.text).or_else(|| crate::late(t).into_iter().next().map(|q| q.text));
        for (t, sure) in [
            ("300 g rice serves 4, how much rice for 10", true), ("250 g of flour make 16 biscuits. How much flour for 40 biscuits?", true), ("A cube has a volume of 64 cm3. How long is one edge?", true), ("A population of 5000 grows by 2% per year. How big is it after 10 years?", true),
            ("A robot welds 40 joints in 5 minutes. How many joints does it weld in 2 hours?", false), ("My phone charges 1 percent every 2 minutes. How long until it goes from 20 to 80 percent?", false),
            ("In a class of 30 there are twice as many girls as boys. How many boys are there?", false),
        ] {
            let q = made(t).unwrap_or_else(|| panic!("nobody read {t}"));
            assert!(tells(t), "{t}");
            assert_eq!(placed(t, &q), sure, "{t} -> {q}");
        }
        for t in ["15% of 80", "km per mile", "What is the sum of 3 and 4?", "is 1 + 3 + 5 + ... + (2n-1) a square"] { assert!(!tells(t), "{t}") }
    }
    #[test]
    fn who_is_what() {
        for (t, q) in [
            ("km per mile", "1 mile in km"), ("how many seconds are there per hour?", "1 hour in seconds"), ("Dollars per euro in March 2024", "1 euro in Dollars in March 2024"), ("dollars per euro", "1 euro in dollars"), ("yen per pound today", "1 pound in yen"),
            ("cents per dollar", "100 * 1"), ("miles per hour", "-"), ("60 km per hour in m/s", "-"), ("grams per litre", "-"), ("beats per minute", "-"), ("percent per degree", "-"), ("fahrenheit per celsius", "9/5"),
            ("3 eggs make 12 pancakes, how many eggs for 40", "3 * (40) / (12)"), ("3 eggs make 12 pancakes, eggs for 40", "3 * (40) / (12)"), ("if 3 eggs make 12 pancakes how many pancakes from 5 eggs", "12 * (5) / (3)"),
            ("250 g flour make 16 biscuits, how much for 40", "250 g * (40) / (16)"), ("250 g of flour make 16 biscuits. How many biscuits do I get from 1 kg?", "16 * (1 kg) / (250 g)"), ("for 16 biscuits i need 250 g flour, how much flour for 40", "250 g * (40) / (16)"),
            ("4 workers need 12 days, how many days for 6 workers", "-"), ("3 shirts dry in 2 hours, how long for 6 shirts", "-"), ("a 30 cm pizza feeds 2, how many does a 40 cm pizza feed", "-"),
            ("average of 80 and 90 weighted 2 and 3", "weighted average of 80, 90 with weights 2, 3"), ("mean of 80 weighted 2 and 90 weighted 3", "weighted average of 80, 90 with weights 2, 3"), ("average of 80 and 90", "-"), ("average weight of 80 kg and 90 kg", "-"),
            ("percentile 90 of 1, 2, 3, 4", "90th percentile of 1, 2, 3, 4"), ("percentile 25 in 10, 20, 30", "25th percentile of 10, 20, 30"), ("percentile rank of 7 in 3, 5, 7", "-"),
            ("I pay with 50 for 38.25, how much change", "change from 50 for 38.25"), ("i pay for 38.25 with 50, what is my change", "change from 50 for 38.25"), ("map scale 1:25000, 6.4 cm is how far", "6.4 cm * 25000 in km"),
            ("30 mpg us in l per 100 km", "30 miles per gallon us in l/100km"), ("8 l/100km in km/l", "100 km / (8 l) in km/l"), ("2 litres of paint cover 24 m^2, how much paint for 60 m^2", "2 litres * (60 m^2) / (24 m^2)"),
            ("a roll covers 5 m^2, how many rolls for 38 m^2", "-"), ("3 eggs make 12 pancakes, how many eggs for 45", "3 * (45) / (12)"),
            ("shortest path from a to d in a-b, b-d, a-c, c-d", "-"), ("hours between 3 march 2025 14:00 and 5 march 2025 09:30", "2 * 24 h + 9 h + 30 min - (14 h + 0 min) in hours"), ("time from 2024-02-28 9 pm to 2024-03-01 3 am", "2 * 24 h + 3 h + 0 min - (21 h + 0 min) in hours"),
            ("longest word of fig, apple", "-"), ("shortest round trip through Paris, Rome, Vienna", "-"), ("longest of 3 km, 2 miles", "-"), ("shortest path a-b 4, b-c 8, a-c 5", "-"),
        ] {
            assert_eq!(asked(t), q, "{t}");
        }
    }
    #[test]
    fn the_answer_has_the_unit_of_the_question() {
        let page = |q: &str, l: &str| { let mut p = crate::read::page(q, crate::found::Found::new("x", "x").answer("x", vec![l.into()], Grade::EXACT, "x")).0; honest(&mut p); p.answer.is_some() };
        for (q, a) in [("how many litres for 300 miles", "10 m"), ("how many hours to fill a tank", "12 kg"), ("how many square metres is that", "4 m")] { assert!(!page(q, a), "{q}") }
        for (q, a) in [("how many litres for 300 miles", "10 gallons"), ("how many minutes is that", "2 hours"), ("how many litres per 100 km", "3 km"), ("how many apples", "3 kg"), ("how many pounds", "3 m"), ("litres for 300 miles", "10 m"), ("how many km", "12")] { assert!(page(q, a), "{q}") }
    }
    #[test]
    fn asked_back() {
        for t in ["3 eggs make 12 pancakes, how many for 40", "average of 80, 90 and 70 weighted 2 and 3", "percentile 20 in 10, 20, 30", "longest of Rhine, Nile, Danube", "which is the longest, Rhine, Nile, Danube", "hours between 30 february 2025 14:00 and 5 march 2025 09:30", "francs per euro in 1990"] {
            assert!(asked(t).starts_with('?'), "{t}: {}", asked(t));
        }
    }
    /// So many A in one B, times so many B in one A, is 1 for all pairs of units of one sort.
    #[test]
    fn there_and_back() {
        let sorts: [&[&str]; 9] = [
            &["km", "miles", "inches", "feet", "yards", "metres", "cm", "nautical miles", "light years"], &["kg", "pounds", "ounces", "grams", "stone", "tonnes", "mg"], &["seconds", "minutes", "hours", "days", "weeks", "ms"], &["litres", "gallons", "pints", "ml", "cups", "cubic feet", "m^3", "tablespoons"],
            &["acres", "hectares", "square miles", "square feet", "km^2"], &["J", "kWh", "kcal", "BTU", "eV"], &["pascals", "bar", "psi", "atm"], &["bits", "bytes", "kB", "GB"], &["degrees", "radians"],
        ];
        for sort in sorts {
            for (a, b) in sort.iter().flat_map(|a| sort.iter().map(move |b| (a, b))).filter(|(a, b)| a != b) {
                let one = |a: &str, b: &str| -> Rat {
                    assert_eq!(asked(&format!("{a} per {b}")), format!("1 {b} in {a}"));
                    let (u, v) = (unit::unit(a).expect(a), unit::unit(b).expect(b));
                    &v.factor / &u.factor
                };
                assert_eq!(&one(a, b) * &one(b, a), Rat::from(1), "{a} {b}");
            }
        }
    }
}
