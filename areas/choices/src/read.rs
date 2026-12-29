//! What people type about choices: conditions in words, things with a weight and a value, who is free when, tasks that wait for others.
use crate::plan::{single, SIGNS};
use quod_area::unit;
use quod_expr::{parse_math, Expr};
use quod_num::Rat;

pub fn list(v: Vec<Expr>) -> Expr {
    Expr::list(v)
}
pub fn rule(name: impl Into<String>, v: Expr) -> Expr {
    Expr::call("Rule", vec![Expr::str(name), v])
}
pub fn tidy(x: &Rat) -> Expr {
    Expr::rat(x.clone())
}
pub fn int(n: usize) -> Rat {
    Rat::from(n as i64)
}

// ---------- conditions ----------
/// Longer ones first, because "no more than" has "more than" in it.
const WORDS: &[(&str, &str)] = &[
    (" is less than or equal to ", "<="), (" is greater than or equal to ", ">="), (" less than or equal to ", "<="), (" greater than or equal to ", ">="), (" must not be more than ", "<="), (" must not exceed ", "<="), (" cannot exceed ", "<="), (" can not exceed ", "<="), (" does not exceed ", "<="),
    (" is no more than ", "<="), (" is not more than ", "<="), (" no more than ", "<="), (" not more than ", "<="), (" is at most ", "<="), (" at most ", "<="), (" up to ", "<="), (" must be at least ", ">="), (" must be at most ", "<="), (" maximum ", "<="), (" max ", "<="),
    (" is no less than ", ">="), (" is not less than ", ">="), (" no less than ", ">="), (" not less than ", ">="), (" is at least ", ">="), (" at least ", ">="), (" min ", ">="),
    (" is less than ", "<"), (" less than ", "<"), (" is smaller than ", "<"), (" smaller than ", "<"), (" is below ", "<"), (" below ", "<"), (" is under ", "<"), (" under ", "<"),
    (" is more than ", ">"), (" more than ", ">"), (" is greater than ", ">"), (" greater than ", ">"), (" is larger than ", ">"), (" larger than ", ">"), (" is above ", ">"), (" above ", ">"), (" over ", ">"),
    (" is equal to ", "="), (" equal to ", "="), (" equals ", "="), (" is exactly ", "="), (" exactly ", "="), (" is ", "="), (" are ", "="),
];
fn sided(t: &str) -> bool {
    t.contains(['<', '>', '=', '≤', '≥'])
}
fn letter(t: &str) -> bool {
    let mut c = t.chars();
    c.next().is_some_and(|c| c.is_ascii_alphabetic()) && c.all(|c| c.is_ascii_digit()) && !["e", "i"].contains(&t)
}
/// Words in small letters; a single letter stays what it is, because X and x are two things.
fn small(t: &str) -> String {
    let alone = |k: usize, c: char| !t[..k].ends_with(char::is_alphabetic) && !t[k + c.len_utf8()..].starts_with(char::is_alphabetic);
    t.char_indices().map(|(k, c)| if alone(k, c) { c } else { c.to_ascii_lowercase() }).collect()
}
/// `x + y at most 4, 2 <= x and y >= 0`, `x, y >= 0`, `x and y whole numbers`
pub fn conditions(t: &str) -> Option<Expr> {
    if t.len() > 2000 || !t.contains(|c: char| c.is_ascii_alphabetic()) {
        return None;
    }
    let mut s = format!(" {} ", small(t.trim()).replace('≤', "<=").replace('≥', ">=").replace("=<", "<=").replace("=>", ">="));
    let marks = ["whole numbers", "whole number", "integers", "integer", "whole", "natural numbers"];
    let above = ["not negative", "nonnegative", "non-negative", "non negative", "not below 0", "not below zero"];
    for w in ["both ", "all ", "must be ", "that ", "such that ", "the "] { s = s.replace(&format!(" {w}"), " ") }
    for (n, w) in [("zero", "0")] { s = s.replace(&format!(" {n} "), &format!(" {w} ")) }
    for w in marks { s = s.replace(&format!(" {w}"), " \u{1}") }
    for w in above { s = s.replace(&format!(" {w}"), " \u{2}") }
    s = s.replace(" positive", " \u{3}");
    for m in ['\u{1}', '\u{2}', '\u{3}'] { for w in ["are", "is", "as", "in", "being"] { s = s.replace(&format!(" {w} {m}"), &format!(" {m}")) } }
    for (w, sign) in WORDS { s = s.replace(w, &format!(" {sign} ")) }
    let (mut out, mut wait): (Vec<Expr>, Vec<Expr>) = (vec![], vec![]);
    for p in s.replace(" and ", ",").replace(['&', ';', '\n'], ",").split(',').map(str::trim).filter(|p| !p.is_empty()) {
        if letter(p) {
            wait.push(Expr::sym(p));
            continue;
        }
        let own = p.trim_end_matches(['\u{1}', '\u{2}', '\u{3}']).trim();
        if own.len() < p.len() {
            // "whole numbers" by itself is about every letter
            if letter(own) { wait.push(Expr::sym(own)) } else if !own.is_empty() || wait.is_empty() && !p.starts_with('\u{1}') { return None }
            for c in p[own.len()..].chars().filter(|c| !c.is_whitespace()) {
                let make = |x: &Expr| match c { '\u{1}' => Expr::call("Element", vec![x.clone(), Expr::sym("Integers")]), '\u{2}' => Expr::call("GreaterEqual", vec![x.clone(), 0.into()]), _ => Expr::call("Greater", vec![x.clone(), 0.into()]) };
                if wait.is_empty() { out.push(make(&Expr::sym("All"))) } else { out.extend(wait.iter().map(make)) }
            }
            wait.clear();
            continue;
        }
        let e = parse_math(p).ok().filter(|_| sided(p))?;
        let v = single(&e)?;
        for x in wait.drain(..) {
            let a = v[0].args();
            out.push(Expr::call(v[0].head_name()?, vec![x, a.get(1)?.clone()]));
        }
        out.push(e);
    }
    let every = list(out.clone()).variables();
    let spread = out.into_iter().flat_map(|e| if e.args().first().is_some_and(|x| x.is_sym("All")) { every.iter().filter(|v| v.as_sym().is_some_and(|s| letter(s.name()))).map(|v| Expr::call(e.head_name().unwrap_or(""), vec![v.clone(), e.args()[1].clone()])).collect() } else { vec![e] }).collect::<Vec<_>>();
    (wait.is_empty() && !spread.is_empty()).then(|| list(spread)).filter(is_conditions)
}
pub fn is_conditions(e: &Expr) -> bool {
    let one = |e: &Expr| e.is_sym("True") || e.is_sym("False") || matches!(e.head_name(), Some("Inequality" | "Element" | "And")) || e.head_name().is_some_and(|h| SIGNS.contains(&h));
    if e.is_list() { !e.is_empty() && e.args().iter().all(one) } else { one(e) }
}
pub fn conditions_said(e: &Expr) -> String {
    let one = |e: &Expr| match e.args_of("Element") { Some([x, _]) => format!("{x} is a whole number"), _ => e.to_string() };
    e.args_of("List").map_or_else(|| one(e), |l| l.iter().map(one).collect::<Vec<_>>().join(", "))
}

// ---------- names with numbers ----------
const FILL: &[&str] = &["a", "an", "the", "of", "for", "at", "with", "and", "is", "are", "worth", "value", "values", "weighs", "weighing", "weight", "costs", "cost", "costing", "needs", "need", "takes", "take", "taking", "uses", "use", "profit", "profits", "earn", "earns", "brings", "bring", "making", "makes", "make", "each", "due", "in", "by", "after", "has", "have", "scores", "score", "points", "kg", "g", "lb", "lbs", "oz", "h", "hr", "hrs", "hours", "hour", "days", "day", "weeks", "week", "min", "mins", "minutes", "minute", "litres", "liters", "l", "dollars", "euros", "eur", "deadline", "long", "+", "-", ":", "per", "euro", "usd", "pounds"];
/// `$2.50`, `3kg`, `12%`, `1,200`: the number in front or behind a sign.
pub fn figure(w: &str) -> Option<Rat> {
    let w = w.trim_matches(|c: char| matches!(c, '$' | '€' | '£' | '(' | ')' | ':' | '%'));
    let k = w.char_indices().find(|(k, c)| !(c.is_ascii_digit() || matches!(c, '.' | ',' | '/') || *k == 0 && *c == '-')).map_or(w.len(), |x| x.0);
    if k == 0 || !w[k..].chars().all(|c| c.is_alphabetic()) || k < w.len() && !FILL.contains(&&w[k..]) {
        return None;
    }
    unit::typed(&w[..k])?.as_rat()
}
/// Pieces of a list, at semicolons and lines if there are any, else at commas.
pub fn pieces(t: &str) -> Vec<&str> {
    let by: &[char] = if t.contains([';', '\n']) { &[';', '\n'] } else { &[','] };
    t.split(by).map(|p| p.trim().trim_start_matches("and ").trim()).filter(|p| !p.is_empty()).collect()
}
/// The unit that a word behind a number stands for. Pounds may be money, so they are none.
fn measure(w: &str) -> Option<&'static str> {
    Some(match w.trim_matches([':', '(', ')']) {
        "kg" | "kilos" => "kg", "g" => "g", "lb" | "lbs" => "lb", "oz" => "oz", "l" | "litres" | "liters" => "L",
        "h" | "hr" | "hrs" | "hour" | "hours" => "h", "min" | "mins" | "minute" | "minutes" => "min", "day" | "days" => "days", "week" | "weeks" => "weeks",
        _ => return None,
    })
}
/// A number with its unit, if it has one.
pub fn amount(e: &Expr) -> Option<(Rat, &str)> {
    match e.args_of("Quantity") { Some([n, u]) => Some((crate::plan::number(n)?, u.as_str()?)), _ => Some((crate::plan::number(e)?, "")) }
}
/// Numbers that are compared or added, all in the first unit that one of them has: 500 g beside 3 kg is half a kilo and
/// not five hundred. Without a unit a number has that of the others. Nothing if they do not measure the same.
pub fn even<'a>(v: impl IntoIterator<Item = &'a Expr>) -> Option<(Vec<Rat>, String)> {
    let v: Vec<(Rat, &str)> = v.into_iter().map(amount).collect::<Option<_>>()?;
    let first = v.iter().map(|x| x.1).find(|u| !u.is_empty()).unwrap_or("");
    let to = unit::unit(first)?;
    let one = |(n, u): &(Rat, &str)| {
        if u.is_empty() || *u == first { return Some(n.clone()) }
        let u = unit::unit(u).filter(|u| u.dim == to.dim && u.zero.is_zero() && to.zero.is_zero())?;
        Some(&(n * &u.factor) / &to.factor)
    };
    Some((v.iter().map(one).collect::<Option<_>>()?, first.to_string()))
}
/// `5/2 h` for a text, and `1 day`
pub fn sized(n: &Rat, u: &str) -> String {
    let u = if *n == Rat::one() && matches!(u, "days" | "weeks") { &u[..u.len() - 1] } else { u };
    if u.is_empty() { tidy(n).to_string() } else { format!("{} {u}", tidy(n)) }
}
/// Numbers with their units in order, and what is left of the words. `2 h 30 min` is one time.
fn figures<'a>(words: impl Iterator<Item = &'a str>) -> (Vec<Expr>, Vec<(usize, &'a str)>) {
    let (mut v, mut other, mut last): (Vec<Expr>, _, bool) = (vec![], vec![], false);
    let mut comma = 0;
    for w in words {
        if w == "," { (comma, last) = (v.len(), false); continue }
        let had = std::mem::replace(&mut last, false);
        if let Some(n) = figure(w) {
            let glued = measure(w.trim_start_matches(|c: char| !c.is_alphabetic()));
            v.push(unit::quantity(tidy(&n), glued.unwrap_or("")));
            last = true;
        } else if let Some((u, l)) = measure(&w.to_lowercase()).zip(v.last_mut().filter(|l| had && l.args_of("Quantity").is_none())) {
            *l = unit::quantity(l.clone(), u);
            last = true;
        } else { other.push((v.len(), w)) }
        if let Some([.., a, b]) = v.get(..).filter(|_| last) {
            let time = |e: &Expr, of: &str| amount(e).filter(|x| x.1 == of).map(|x| x.0);
            if let Some((h, m)) = time(a, "h").zip(time(b, "min")).filter(|_| had && v.len() > comma + 1) {
                let all = unit::quantity(tidy(&(&h + &(&m / &Rat::from(60)))), "h");
                v.truncate(v.len() - 2);
                v.push(all);
            }
        }
    }
    (v, other)
}
/// `tent 3 kg worth 10`: a name and its numbers in order. Without a name it gets a letter.
pub fn named(p: &str, k: usize) -> Option<(String, Vec<Expr>)> {
    let mut name: Vec<&str> = vec![];
    let p = p.replace(',', " , ");
    let words: Vec<&str> = p.split_whitespace().collect();
    let (v, other) = figures(words.iter().copied());
    for (before, w) in other {
        match before {
            _ if FILL.contains(&w.trim_matches([':', '(', ')']).to_lowercase().as_str()) => {}
            // A word that is no name behind the first number
            1.. => return None,
            0 => name.push(w.trim_end_matches(':')),
        }
    }
    // "10 kg: tent 3 kg": the kg in front belongs to what stands before it
    if !name.is_empty() && words.first().is_some_and(|w| measure(w).is_some()) { return None }
    // In "a 3, b 2" the a is a name and no article
    let first = p.split_whitespace().next().unwrap_or("").trim_end_matches(':');
    // "items 5 kg worth 10, 4 kg worth 40": that is what they are, and not the name of the first one
    if k == 0 && matches!(name[..], ["items" | "things" | "objects"]) { name.clear() }
    let name = if !name.is_empty() { name.join(" ") } else if first.len() == 1 && first.starts_with(char::is_alphabetic) { first.into() } else { char::from(b'A' + (k % 26) as u8).to_string() };
    (!v.is_empty() && name.len() < 40).then_some((name, v))
}
/// Rows of a name and so many numbers, `{{"tent", {3, 10}}, ...}`; with 0 any number of them, the same in every row.
fn rows(t: &str, n: usize) -> Option<Expr> {
    if t.len() > 5000 || !t.contains(|c: char| c.is_ascii_digit()) {
        return None;
    }
    // Two sorts of money cannot be compared
    if ["$", "€", "£"].iter().filter(|c| t.contains(*c)).count() > 1 { return None }
    let v: Vec<(String, Vec<Expr>)> = pieces(t).into_iter().enumerate().map(|(k, p)| named(p, k)).collect::<Option<_>>()?;
    let want = if n == 0 { v.first()?.1.len() } else { n };
    let mut names: Vec<&String> = v.iter().map(|x| &x.0).collect();
    names.sort_unstable();
    names.dedup();
    (v.len() > 1 && names.len() == v.len() && v.iter().all(|x| x.1.len() == want)).then(|| list(v.iter().map(|(n, v)| list(vec![Expr::str(n.as_str()), list(v.clone())])).collect())).filter(is_table)
}
pub fn numbers(e: &Expr) -> Option<Vec<Rat>> {
    even(e.args_of("List")?).map(|x| x.0)
}
pub type Rows = Vec<(String, Vec<Rat>)>;
/// The rows of a call, also as a plain matrix, whose rows get letters.
fn cells(e: &Expr) -> Option<Vec<(String, &[Expr])>> {
    let v: Vec<(String, &[Expr])> = e.args_of("List")?.iter().enumerate().map(|(k, r)| match r.args_of("List")? {
        [n, v] if v.is_list() => Some((n.as_str()?.to_string(), v.args())),
        [n, v @ ..] if n.as_str().is_some() => Some((n.as_str()?.to_string(), v)),
        v => Some((char::from(b'A' + (k % 26) as u8).to_string(), v)),
    }).collect::<Option<_>>()?;
    (!v.is_empty() && v.iter().all(|r| r.1.len() == v[0].1.len() && !r.1.is_empty())).then_some(v)
}
/// The rows in numbers, and the unit of each column.
pub fn measured(e: &Expr) -> Option<(Rows, Vec<String>)> {
    let v = cells(e)?;
    let by: Vec<(Vec<Rat>, String)> = (0..v[0].1.len()).map(|k| even(v.iter().map(|r| &r.1[k]))).collect::<Option<_>>()?;
    Some((v.iter().enumerate().map(|(i, r)| (r.0.clone(), by.iter().map(|c| c.0[i].clone()).collect())).collect(), by.into_iter().map(|c| c.1).collect()))
}
pub fn table(e: &Expr) -> Option<Rows> {
    measured(e).map(|x| x.0)
}
pub fn table_said(e: &Expr) -> String {
    let one = |e: &Expr| amount(e).map_or(e.to_string(), |(n, u)| sized(&n, u));
    cells(e).map_or_else(|| e.to_string(), |v| v.iter().map(|(n, v)| format!("{n} ({})", v.iter().map(one).collect::<Vec<_>>().join(", "))).collect::<Vec<_>>().join(", "))
}
fn wide(e: &Expr, n: usize) -> bool {
    table(e).is_some_and(|v| n == 0 || v[0].1.len() == n)
}
pub fn is_table(e: &Expr) -> bool {
    wide(e, 0)
}
pub fn read_table(t: &str) -> Option<Expr> {
    // [[9, 2, 7], [6, 4, 3]]: people without names get letters
    let m: String = t.trim().replace('[', "{").replace(']', "}").chars().filter(|c| !c.is_whitespace()).collect();
    if let Some(rows) = m.strip_prefix("{{").and_then(|m| m.strip_suffix("}}")) {
        let v: Option<Vec<Expr>> = rows.split("},{").enumerate().map(|(k, r)| Some(list(vec![Expr::str(char::from(b'A' + (k % 26) as u8).to_string()), list(r.split(',').map(unit::exact).collect::<Option<_>>()?)]))).collect();
        return v.filter(|v| v.len() <= 26).map(list).filter(is_table);
    }
    rows(t, 0)
}
pub fn is_pairs(e: &Expr) -> bool {
    wide(e, 2) && table(e).is_some_and(|v| v.iter().all(|r| r.1.iter().all(|x| !x.is_neg())))
}
pub fn read_pairs(t: &str) -> Option<Expr> {
    rows(t, 2).filter(is_pairs)
}
/// `3, 4, 5` and `3 4 and 5`, also with units
pub fn read_numbers(t: &str) -> Option<Expr> {
    let t = t.replace(" and ", " , ").replace(',', " , ");
    let (v, other) = figures(t.trim_matches(['{', '}', '[', ']']).split_whitespace());
    (v.len() > 1 && other.iter().all(|w| FILL.contains(&w.1))).then(|| list(v))
}
pub fn is_numbers(e: &Expr) -> bool {
    e.args_of("List").is_some_and(|v| !v.is_empty() && v.iter().all(|x| amount(x).is_some_and(|a| unit::unit(a.1).is_some())))
}
/// `5` and `5 kg`: how much can be carried.
pub fn read_room(t: &str) -> Option<Expr> {
    let (v, other) = figures(t.split_whitespace());
    match &v[..] { [x] if other.is_empty() => Some(x.clone()), [x] if other.len() == 1 && other[0] == (1, "pounds") => Some(unit::quantity(x.clone(), "lb")), _ => None }
}

// ---------- packs and pieces ----------
/// `6 for 2.10 and 10 for 3.20`, `a 6-pack at $2`: how many, and the price.
pub fn read_packs(t: &str) -> Option<Expr> {
    let low = t.trim().to_lowercase();
    if !low.contains([' ']) || low.len() > 2000 { return None }
    // "2 get 1 free. A shirt costs 10. What do 6 cost?" is a story with a rule of its own, and no list of packs
    if low.contains('?') || low.contains(". ") || low.split(|c: char| !c.is_alphanumeric()).any(|w| ["free", "get", "pay", "what", "how", "off", "half", "second"].contains(&w)) { return None }
    let mut v = vec![];
    for p in low.replace(" or ", ",").replace(" and ", ",").replace(';', ",").split(',').map(str::trim).filter(|p| !p.is_empty()) {
        let (n, price) = [" for ", " at ", " cost ", " costs ", " @ ", ": "].iter().find_map(|s| p.split_once(s))?;
        let n = n.trim_start_matches("a ").trim_start_matches("pack of ").trim_start_matches("packs of ");
        let n = n.split([' ', '-']).next()?.parse::<i64>().ok().filter(|n| *n > 0)?;
        let price = price.trim();
        let price = unit::read(price).filter(|e| e.args_of("Quantity").is_some()).or_else(|| figure(price.split(' ').next()?).map(|r| tidy(&r)))?;
        v.push(list(vec![n.into(), price]));
    }
    Some(list(v)).filter(is_packs)
}
/// The number of a price and its coin.
pub fn price(e: &Expr) -> Option<(Rat, String)> {
    match e.args_of("Quantity") { Some([n, u]) => Some((n.as_rat()?, u.as_str()?.to_string())), _ => Some((crate::plan::number(e)?, String::new())) }
}
pub fn is_packs(e: &Expr) -> bool {
    let coin = |e: &Expr| e.args().get(1).and_then(price).map(|p| p.1);
    e.args_of("List").is_some_and(|v| !v.is_empty() && v.iter().all(|p| p.is_list() && p.len() == 2 && p.args()[0].as_i64().is_some_and(|n| n > 0) && price(&p.args()[1]).is_some_and(|x| !x.0.is_neg()) && coin(p) == coin(&v[0])))
}
pub fn packs_said(e: &Expr) -> String {
    e.args().iter().map(|p| format!("{} for {}", p.args()[0], shown(&p.args()[1]))).collect::<Vec<_>>().join(", ")
}
/// Money and lengths as people write them.
pub fn shown(e: &Expr) -> String {
    match price(e) {
        Some((n, u)) => {
            let money = ["$", "EUR", "GBP"].contains(&u.as_str());
            let t = if money || u.is_empty() && !n.is_int() && (&n * &Rat::from(100)).is_int() { format!("{:.2}", n.to_f64()) } else if n.is_int() { n.num().to_string() } else { format!("{}", (n.to_f64() * 1e6).round() / 1e6) };
            match u.as_str() { "" => t, "$" => format!("${t}"), "EUR" => format!("\u{20ac}{t}"), "GBP" => format!("\u{a3}{t}"), u => format!("{t} {u}") }
        }
        None => e.to_string(),
    }
}
/// `3 of 80 cm and 4 of 50 cm`, `3 x 80 cm, 4 x 50 cm`, `3 pieces of 80 cm`
pub fn read_cuts(t: &str) -> Option<Expr> {
    let low = t.trim().to_lowercase();
    if !low.starts_with(|c: char| c.is_ascii_digit()) || low.len() > 2000 { return None }
    let mut v = vec![];
    for p in low.replace(" and ", ",").replace(';', ",").split(',').map(str::trim).filter(|p| !p.is_empty()) {
        let k = p.find(|c: char| !c.is_ascii_digit())?;
        let n = p[..k].parse::<i64>().ok().filter(|n| (1..=500).contains(n))?;
        let mut r = p[k..].trim();
        for w in ["pieces", "piece", "boards", "planks", "parts", "lengths", "shelves", "strips", "pipes", "times", "x", "×", "of", "at", "with", "each"] { r = r.strip_prefix(w).unwrap_or(r).trim_start() }
        v.push(list(vec![n.into(), unit::read(r.trim_end_matches("each").trim())?]));
    }
    // "3 x 80, 4 x 50 cm" has the unit at the end only, and is not read
    Some(list(v)).filter(is_cuts)
}
/// The number of a length in millimetres.
pub fn millimetres(e: &Expr) -> Option<Rat> {
    let (n, u) = (e.args_of("Quantity")?[0].as_rat()?, unit::of(e)?);
    let mm = unit::unit("mm")?;
    (u.dim == mm.dim && u.zero.is_zero() && !n.is_neg() && !n.is_zero()).then(|| &(&n * &u.factor) / &mm.factor)
}
pub fn is_cuts(e: &Expr) -> bool {
    e.args_of("List").is_some_and(|v| !v.is_empty() && v.iter().all(|p| p.is_list() && p.len() == 2 && p.args()[0].as_i64().is_some_and(|n| n > 0) && millimetres(&p.args()[1]).is_some()))
}
pub fn cuts_said(e: &Expr) -> String {
    e.args().iter().map(|p| format!("{} of {}", p.args()[0], shown(&p.args()[1]))).collect::<Vec<_>>().join(", ")
}

// ---------- times and people ----------
/// `9`, `9:30`, `9am`, `2 pm`, `14.30` in hours.
fn clock(t: &str) -> Option<Rat> {
    let t = t.trim();
    let (t, add) = if let Some(x) = t.strip_suffix("pm") { (x.trim(), 12) } else if let Some(x) = t.strip_suffix("am") { (x.trim(), 0) } else if t == "noon" { ("12", 0) } else { (t.strip_suffix('h').unwrap_or(t), -1) };
    let (h, m) = t.split_once([':', '.']).unwrap_or((t, "0"));
    let (mut h, m) = (h.parse::<i64>().ok()?, m.parse::<i64>().ok()?);
    if t.contains([':', '.']) && t.len() < 4 || !(0..60).contains(&m) || !(0..=24).contains(&h) || add >= 0 && !(1..=12).contains(&h) { return None }
    if add == 12 && h < 12 { h += 12 }
    if add == 0 && h == 12 { h = 0 }
    Some(&Rat::from(h) + &Rat::frac(m, 60)).filter(|x| *x <= Rat::from(24))
}
/// `9-12`, `10:00 to 15:30`, `9 to 5`, which ends in the afternoon
fn span(t: &str) -> Option<(Rat, Rat)> {
    let (a, b) = ["-", "–", " to ", " until ", " till "].iter().find_map(|s| t.split_once(s))?;
    let (mut a0, mut b0) = (clock(a)?, clock(b)?);
    let half = Rat::from(12);
    if b.trim().ends_with("pm") && !a.trim().ends_with("am") && !a.contains("pm") && a0 < half && &a0 + &half < b0 { a0 = &a0 + &half }
    if b0 <= a0 && b0 < half && !b.contains("am") { b0 = &b0 + &half }
    (a0 < b0).then_some((a0, b0))
}
pub fn hour(x: &Rat) -> String {
    let m = (x * &Rat::from(60)).floor().to_i64().unwrap_or(0);
    format!("{}:{:02}", m / 60, m % 60)
}
pub type Free = Vec<(String, Vec<(Rat, Rat)>)>;
/// `anna 9-12 and 14-17, ben 10-15`
fn free(t: &str) -> Option<Free> {
    let low = t.trim().replace(" from ", " ").replace(" is free ", " ").replace(" is available ", " ").replace(" can ", " ").replace(" between ", " ");
    let mut out: Free = vec![];
    for (k, p) in low.split([',', ';', '\n']).map(|p| p.trim().trim_start_matches("and ").trim()).filter(|p| !p.is_empty()).enumerate() {
        // The name goes as far as the first number, or `noon`
        let cut = p.find(|c: char| c.is_ascii_digit())?;
        let name = p[..cut].trim().trim_end_matches(':').trim_end_matches(" from").trim();
        // Hours of different days cannot be compared here
        if name.split_whitespace().any(|w| DAYS.contains(&&slot(w)[..])) { return None }
        let v = p[cut..].replace(" or ", " and ").to_lowercase().split(" and ").map(span).collect::<Option<Vec<_>>>()?;
        match (name.is_empty(), out.last_mut()) {
            // "anna 9-12, 14-17, ben 10-15": hers as well, but a list without any names is one of things
            (true, Some(l)) if k > 0 && out_named(&l.0) => l.1.extend(v),
            (true, _) => out.push((format!("\u{b7}{}", k + 1), v)),
            _ => out.push((name.to_string(), v)),
        }
    }
    // What had no name has none
    let name = |n: &str| if out_named(n) { n.to_string() } else { String::new() };
    Some(out.into_iter().map(|(n, v)| (name(&n), v)).collect())
}
fn out_named(n: &str) -> bool {
    !n.starts_with('\u{b7}')
}
pub fn read_free(t: &str) -> Option<Expr> {
    if t.len() > 5000 || !t.contains(|c: char| c.is_ascii_digit()) { return None }
    let v = free(t).filter(|v| v.len() > 1)?;
    Some(list(v.into_iter().map(|(n, v)| list(vec![Expr::str(n), list(v.iter().map(|s| list(vec![tidy(&s.0), tidy(&s.1)])).collect())])).collect()))
}
pub fn spans(e: &Expr) -> Option<Free> {
    let v = e.args_of("List")?.iter().map(|r| match r.args_of("List")? {
        [n, v] => Some((n.as_str()?.to_string(), v.args_of("List")?.iter().map(|s| match &numbers(s)?[..] { [a, b] if a < b && !a.is_neg() => Some((a.clone(), b.clone())), _ => None }).collect::<Option<Vec<_>>>()?)),
        _ => None,
    }).collect::<Option<Free>>()?;
    (!v.is_empty() && v.iter().all(|x| !x.1.is_empty())).then_some(v)
}
pub fn is_free(e: &Expr) -> bool {
    spans(e).is_some()
}
pub fn free_said(e: &Expr) -> String {
    spans(e).unwrap_or_default().iter().map(|(n, v)| format!("{n} {}", v.iter().map(|s| format!("{} to {}", hour(&s.0), hour(&s.1))).collect::<Vec<_>>().join(" and "))).collect::<Vec<_>>().join(", ")
}
const DAYS: &[&str] = &["monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday"];
/// Mon, tues and Wednesday are days, whoever writes them how.
fn slot(w: &str) -> String {
    let l = w.to_lowercase();
    let l = l.trim_end_matches('.');
    let short = if l.len() > 3 { l.strip_suffix('s').unwrap_or(l) } else { l };
    DAYS.iter().find(|d| l.len() > 2 && (d.starts_with(l) || d.starts_with(short) || short == **d)).map_or(w.to_string(), |d| d.to_string())
}
/// `anna: mon, tue; ben: tue, wed` and `anna mon tue, ben tue wed`: who can when.
pub fn read_can(t: &str) -> Option<Expr> {
    if t.len() > 5000 || !t.contains([',', ';', '\n', ':']) { return None }
    let t = t.trim().replace(" and ", " ").replace(" or ", " ");
    let parts: Vec<String> = if t.contains([';', '\n']) { t.split([';', '\n']).map(String::from).collect() } else if t.matches(':').count() > 1 {
        // "anna: mon, tue, ben: wed": a new one begins with the word before a colon
        let mut v: Vec<String> = vec![];
        for w in t.replace(',', " ").split_whitespace() { if w.ends_with(':') || v.is_empty() { v.push(w.into()) } else { let l = v.last_mut()?; *l += " "; *l += w } }
        v
    } else { t.split(',').map(String::from).collect() };
    let mut out = vec![];
    for p in parts.iter().map(|p| p.trim()).filter(|p| !p.is_empty()) {
        let w: Vec<&str> = p.split(|c: char| c.is_whitespace() || c == ',').filter(|w| !w.is_empty() && !["can", "on", "is", "free", "works", "available", "only", "has", "time", "could", "work"].contains(w)).collect();
        let (n, s) = w.split_first().filter(|x| !x.1.is_empty() && x.0.starts_with(char::is_alphabetic))?;
        out.push(list(vec![Expr::str(n.trim_end_matches(':')), list(s.iter().map(|s| Expr::str(slot(s))).collect())]));
    }
    let e = list(out);
    // Words with commas are everywhere: somebody has to be there who can do one of the same as another, or a day
    let v = can(&e)?;
    (v.len() > 1 && v.iter().flat_map(|x| &x.1).any(|s| DAYS.contains(&s.as_str()) || v.iter().filter(|y| y.1.contains(s)).count() > 1)).then_some(e)
}
pub type Can = Vec<(String, Vec<String>)>;
pub fn can(e: &Expr) -> Option<Can> {
    let text = |e: &Expr| e.as_str().map(String::from);
    let v: Can = e.args_of("List")?.iter().map(|r| match r.args_of("List")? { [n, v] => Some((text(n)?, v.args_of("List")?.iter().map(text).collect::<Option<Vec<_>>>()?)), _ => None }).collect::<Option<_>>()?;
    (!v.is_empty() && v.len() < 300).then_some(v)
}
pub fn is_can(e: &Expr) -> bool {
    can(e).is_some()
}
pub fn can_said(e: &Expr) -> String {
    can(e).unwrap_or_default().iter().map(|(n, v)| format!("{n}: {}", v.join(", "))).collect::<Vec<_>>().join("; ")
}
/// `a 3 days, b 2 after a, c 4 after a and b`: how long, and what has to be done before.
pub fn read_tasks(t: &str) -> Option<Expr> {
    if t.len() > 5000 || !t.contains(|c: char| c.is_ascii_digit()) || !t.contains([',', ';', '\n']) { return None }
    let mut out: Vec<Expr> = vec![];
    // "after b, c" goes on behind the comma: a piece without a number belongs to the one before
    let mut whole: Vec<String> = vec![];
    for p in pieces(&t.trim().replace(" depends on ", " after ").replace(" needs ", " after ").replace(" following ", " after ").replace(" follows ", " after ").replace(" then ", " ")) {
        match whole.last_mut() { Some(l) if l.contains(" after ") && !p.contains(|c: char| c.is_ascii_digit()) => *l = format!("{l} {p}"), _ => whole.push(p.into()) }
    }
    for p in &whole {
        let (own, before) = p.split_once(" after ").unwrap_or((p.as_str(), ""));
        let (n, v) = named(own, 0)?;
        let [d] = &v[..] else { return None };
        let b = before.replace(" and ", " ").split([' ', ',', '&', '+']).filter(|w| !w.is_empty()).map(Expr::str).collect();
        out.push(list(vec![Expr::str(n), d.clone(), list(b)]));
    }
    Some(list(out)).filter(is_tasks)
}
pub type Tasks = Vec<(String, Rat, Vec<usize>)>;
/// The tasks, and the unit of their times. Every name that something waits for has to be there.
pub fn tasks(e: &Expr) -> Option<(Tasks, String)> {
    let v: Vec<(&str, &Expr, &[Expr])> = e.args_of("List")?.iter().map(|t| match t.args_of("List")? { [n, d, b] => Some((n.as_str()?, d, b.args_of("List")?)), _ => None }).collect::<Option<_>>()?;
    let (long, unit) = even(v.iter().map(|t| t.1))?;
    let at = |x: &Expr| { let x = x.as_str()?; v.iter().position(|t| t.0.eq_ignore_ascii_case(x)) };
    let t: Tasks = v.iter().zip(long).map(|(t, d)| Some((t.0.to_string(), Some(d).filter(|d| !d.is_neg())?, t.2.iter().map(at).collect::<Option<_>>()?))).collect::<Option<_>>()?;
    let mut n: Vec<&str> = v.iter().map(|t| t.0).collect();
    n.sort_unstable();
    n.dedup();
    (n.len() == t.len() && t.len() > 1 && t.len() < 300).then_some((t, unit))
}
pub fn is_tasks(e: &Expr) -> bool {
    tasks(e).is_some()
}
pub fn tasks_said(e: &Expr) -> String {
    let (v, u) = tasks(e).unwrap_or_default();
    v.iter().map(|(n, d, b)| format!("{n} takes {}{}", sized(d, &u), if b.is_empty() { String::new() } else { format!(" after {}", b.iter().map(|k| v[*k].0.as_str()).collect::<Vec<_>>().join(" and ")) })).collect::<Vec<_>>().join(", ")
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn conditions_are_read_in_words() {
        let c = |t: &str| conditions(t).map(|e| conditions_said(&e));
        assert_eq!(c("x at most 4, 2y no more than 12 and 3x + 2y <= 18").as_deref(), Some("x <= 4, 2*y <= 12, 3*x + 2*y <= 18"));
        assert_eq!(c("x + y <= 7, x, y >= 0, x and y whole numbers").as_deref(), Some("x + y <= 7, x >= 0, y >= 0, x is a whole number, y is a whole number"));
        assert_eq!(c("x + 2y <= 7.5, integers").as_deref(), Some("x + 2*y <= 15/2, x is a whole number, y is a whole number"));
        assert_eq!(c("x + y = 1").as_deref(), Some("x + y == 1"));
        assert!(c("the milk").is_none() && c("x").is_none() && c("x and y").is_none());
    }
    #[test]
    fn times_names_and_packs() {
        assert_eq!(free_said(&read_free("anna 9-12, ben 10:30 to 3pm, carl 11-1 and 2 to 5").unwrap()), "anna 9:00 to 12:00, ben 10:30 to 15:00, carl 11:00 to 13:00 and 2:00 to 5:00");
        assert_eq!(can_said(&read_can("anna mon tue, ben: tues wed").unwrap()), "anna: monday, tuesday; ben: tuesday, wednesday");
        assert_eq!(tasks_said(&read_tasks("a 3 days, b 2 days after a, c 4 after a and b").unwrap()), "a takes 3 days, b takes 2 days after a, c takes 4 days after a and b");
        assert!(read_tasks("a 3, b 2 after z").is_none());
        assert_eq!(tasks_said(&read_tasks("dig 2 days, pour 1 day after dig, dry 1 week after dig, pour").unwrap()), "dig takes 2 days, pour takes 1 day after dig, dry takes 7 days after dig and pour");
        assert!(read_tasks("a 3 days, b 2 kg after a").is_none());
        assert_eq!(packs_said(&read_packs("6 for $2.10 and 10 for $3.20").unwrap()), "6 for $2.10, 10 for $3.20");
        assert_eq!(table_said(&read_pairs("tent 3 kg worth 10, stove 2 kg worth 6").unwrap()), "tent (3 kg, 10), stove (2 kg, 6)");
        assert_eq!(table(&read_pairs("tent 3 kg worth 10, stove 500 g worth 6").unwrap()).unwrap()[1].1[0], Rat::frac(1, 2));
        assert!(read_pairs("tent 3 kg worth 10, stove 2 h worth 6").is_none() && read_pairs("tent 3 kg at $10, stove 2 kg at €6").is_none());
        assert_eq!(numbers(&read_numbers("2 h 30 min, 1 h, 90 min").unwrap()), Some(vec![Rat::frac(5, 2), Rat::one(), Rat::frac(3, 2)]));
        assert_eq!(read_table("[[9, 2, 7], [6, 4, 3]]").unwrap(), read_table("A 9 2 7, B 6 4 3").unwrap());
        assert_eq!(cuts_said(&read_cuts("3 pieces of 80 cm and 4 x 50 cm").unwrap()), "3 of 80 cm, 4 of 50 cm");
    }
}
