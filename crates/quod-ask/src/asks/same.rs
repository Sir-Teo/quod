//! Sentences that ask the same as a shorter one. They stand in `data/asks/same.txt`, each with examples that the test goes through.
use crate::teller::{Said, Turn};
use crate::words::fits;
use quod_num::Rat;
use std::sync::OnceLock;

const FILE: &str = include_str!("../../data/asks/same.txt");
struct Row { pattern: &'static str, words: bool, guard: Option<(usize, &'static str, i64)>, to: &'static str, note: Option<&'static str> }

fn rows() -> &'static [Row] {
    static ROWS: OnceLock<Vec<Row>> = OnceLock::new();
    ROWS.get_or_init(|| FILE.lines().filter(|l| !l.is_empty() && !l.starts_with("# ") && !l.starts_with("= ") && !l.starts_with("! ") || l.starts_with("# less") || l.starts_with("# more")).map(|l| {
        let (p, to) = l.split_once(" => ").unwrap_or_else(|| panic!("no => in {l}"));
        let (to, note) = to.split_once(" | ").map_or((to, None), |(a, b)| (a, Some(b)));
        let (p, words) = p.strip_suffix(" where words").map_or((p, false), |p| (p, true));
        let (pattern, guard) = p.split_once(" where $").map_or((p, None), |(p, g)| (p, Some(g)));
        let guard = guard.and_then(|g| { let mut w = g.split(' '); let k = w.next()?.parse().ok()?; let s = w.next()?; Some((k, s, w.next()?.parse().ok()?)) });
        Row { pattern, words, guard, to, note }
    }).collect())
}
fn filled(t: &str, c: &[&str]) -> Option<String> {
    // `$1%` is a percentage as it was typed
    let t = &c.iter().enumerate().filter(|(_, x)| x.ends_with('%')).fold(t.to_string(), |t, (k, x)| t.replace(&format!("${}%", k + 1), x));
    let t = c.iter().enumerate().rev().fold(t.to_string(), |t, (k, x)| t.replace(&format!("${}", k + 1), &match x.strip_suffix('%') { Some(p) => format!("{p}/100"), None => x.trim_end_matches(['.', ',']).to_string() }));
    let Some((a, r)) = t.split_once('{').filter(|(_, r)| r.split_once('}').is_some_and(|(x, _)| x.ends_with("-1"))) else { return Some(t) };
    let (x, b) = r.split_once('}')?;
    Some(format!("{a}{}{b}", x.strip_suffix("-1")?.parse::<i64>().ok()? - 1))
}
pub(crate) fn read(t: &str) -> Turn {
    let t = t.trim_end_matches(['?', '.', ' ']);
    if t.len() > 200 { return Turn::No }
    coded(t).or_else(|| sequence(t)).or_else(|| country(t)).or_else(|| clock(t)).or_else(|| check(t)).or_else(|| share(t)).or_else(|| dealt(t)).or_else(|| priced(t)).or_else(|| listed(t)).map_or(Turn::No, Turn::To)
}
/// "Day 366 of 2027": a year ends, and the next one is not meant.
pub(crate) fn beyond(t: &str) -> Option<String> {
    let c = fits(t.trim_end_matches(['?', '.', ' ']), "(what) (date) (is) (the) day (number) # of|in (the) (year) #").into_iter().next()?;
    let (n, y) = (c[0].parse::<u32>().ok()?, c[1].parse::<i32>().ok()?);
    let all = if quod_life::date::is_leap(y) { 366 } else { 365 };
    (n == 0 || n > all).then(|| format!("The year {y} has {all} days, counted from 1. There is no day {n} in it"))
}
pub(crate) fn known(t: &str) -> bool { matches!(read(t), Turn::To(_)) }
fn listed(t: &str) -> Option<Said> {
    let mut w: Vec<String> = t.replace("-person ", " person ").replace("-seater ", " seater ").replace("-seat ", " seat ").split(' ').map(String::from).collect();
    // "the 100th day of 2026"
    for k in 1..w.len() { if w[k] == "day" { if let Some(n) = ["st", "nd", "rd", "th"].iter().find_map(|e| w[k - 1].strip_suffix(e)).filter(|n| n.parse::<u32>().is_ok()) { w[k - 1] = n.to_string() } } }
    let spaced = w.join(" ");
    for r in rows() {
        let Some(c) = fits(&spaced, r.pattern).into_iter().find(|c| places(r, c)) else { continue };
        return Some(Said::from((filled(r.to, &c)?, r.note.and_then(|n| filled(n, &c)))).by("asked", r.pattern));
    }
    None
}
/// Does what was found belong into the places: numbers in those for a number and no second sentence in those for words?
fn places(r: &Row, c: &[&str]) -> bool {
    let holds = r.guard.is_none_or(|(k, sign, n)| c.get(k - 1).and_then(|x| x.parse::<i64>().ok()).is_some_and(|x| match sign { "<" => x < n, "<=" => x <= n, ">" => x > n, _ => false }));
    let whole = r.to.contains("Prime") || r.to.contains("Partitions") || r.to.contains("Binomial") || r.to.contains("lcm") || r.to.contains("Floor") || r.to.contains("{$1-1}");
    let kinds = r.pattern.split(' ').filter(|x| x.contains(['#', '*']));
    let number = |x: &str| Rat::parse(x.strip_suffix('%').filter(|_| r.to.contains("(1 - $2)") || r.to.contains('%')).unwrap_or(x)).is_some() || x.split_once('/').is_some_and(|(a, b)| Rat::parse(a).is_some() && Rat::parse(b).is_some());
    let unit = |x: &str| quod_area::unit::unit(x).is_some();
    // Metres and kilograms have no ratio without a unit
    let sort = |x: Option<&&str>| x.and_then(|x| quod_area::unit::unit(x)).map(|u| u.dim);
    if r.pattern.starts_with("ratio") && sort(c.get(1)) != sort(c.get(3)) { return false }
    let shares = |k: usize| r.to.contains(&format!("${}%", k + 1));
    if r.to.contains('%') && (0..c.len()).any(|k| shares(k) != c[k].ends_with('%')) { return false }
    holds && kinds.zip(c).map(|(k, x)| (k, x.trim_end_matches([',', '.']))).all(|(k, x)| match k {
        "*" if r.pattern.starts_with("ratio") => unit(x),
        "*" if r.to.contains("weighted") => x.split(' ').count() < 3,
        "*" if r.to.starts_with("solve") => crate::words::math(x).is_some_and(|e| e.variables().len() == 1 && e.variables().iter().any(|v| v.to_string() == "x")),
        "*" if r.words => x.split(' ').count() < 5 && !number(x),
        "*" => number(x),
        _ if r.pattern.starts_with("how many times") && r.to.starts_with("($1) / ") => number(x) || x.split_once(' ').is_some_and(|(n, u)| number(n) && unit(u)),
        _ => number(x) && (!whole || x.bytes().all(|b| b.is_ascii_digit())),
    })
}
/// A word of school before a formula in the language: "solve Abs[x] < 3". Read as a product it would be s*o*l*v*e.
pub(crate) fn coded(t: &str) -> Option<Said> {
    let (w, f) = t.split_once(' ')?;
    let f = f.trim();
    // Each bracket belongs to a name such as Sin: "over [0, 3]" is no call
    let named = |k: usize| f[..k].rsplit(|c: char| !c.is_ascii_alphanumeric()).next().is_some_and(|n| n.starts_with(|c: char| c.is_ascii_uppercase()));
    if !f.contains('[') || !f.match_indices('[').all(|(k, _)| named(k)) { return None }
    let head = match w.to_lowercase().as_str() { "solve" => "Solve", "factor" | "factorise" | "factorize" => "Factor", "simplify" => "Simplify", "expand" => "Expand", "integrate" => "Integrate", "differentiate" | "derive" => "D", _ => return None };
    let (f, range) = match f.split_once(" from ").filter(|_| head == "Integrate") { Some((f, r)) => (f, Some(r.split_once(" to ")?)), None => (f, None) };
    let e = quod_expr::parse(f).ok()?;
    // Words behind it that are no part of a formula
    if e.variables().iter().any(|v| v.to_string().chars().count() > 2) { return None }
    let v: Vec<String> = e.variables().iter().map(|v| v.to_string()).collect();
    let x = match &v[..] { [x] => x.as_str(), v if v.iter().any(|v| v == "x") => "x", _ if matches!(head, "Factor" | "Simplify" | "Expand") => "", _ => return None };
    let code = match (head, range) {
        ("Solve", _) => {
            let order = e.any(&mut |t| matches!(t.head_name(), Some("Less" | "Greater" | "LessEqual" | "GreaterEqual")));
            if !order && !f.contains('=') { return None }
            format!("{}[{}, {x}]", if order { "Reduce" } else { "Solve" }, if f.contains("==") || order { f.into() } else { f.replacen('=', "==", 1) })
        }
        ("D", _) => format!("D[{f}, {x}]"),
        ("Integrate", Some((a, b))) => format!("Integrate[{f}, {{{x}, {a}, {b}}}]"),
        ("Integrate", None) => format!("Integrate[{f}, {x}]"),
        (h, _) => format!("{h}[{f}]"),
    };
    quod_expr::parse(&code).ok()?;
    Some(Said::from(code).by("asked", "a formula in the language"))
}
/// "What time is it in Tokyo when it is 9 am in Berlin in July": clocks are changed in summer, so the month counts.
fn clock(t: &str) -> Option<Said> {
    const MONTHS: [&str; 12] = ["january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december"];
    let c = fits(t, "what time (is) (it) (is) in * when|if (it) (is) * in * in *").into_iter().find(|c| MONTHS.contains(&c[3].to_lowercase().as_str()) && c[1].split(' ').count() < 3 && !c[0].contains(" in ") && !c[2].contains(" in "))?;
    Some(Said::from((format!("{} on 15 {} in {} in {}", c[1], c[3], c[2], c[0]), Some(format!("The middle of {} is taken, because clocks are changed in some weeks of spring and autumn", c[3])))).by("asked", "a clock in a month"))
}
/// "Half of a third of 60": fractions said one after the other, behind them a number, which may have a unit
fn share(t: &str) -> Option<Said> {
    let c = fits(t, "(what) (is) (calculate) (a|an|one) half|third|quarter|fifth|sixth|eighth|tenth of (a|an|one) half|third|quarter|fifth|sixth|eighth|tenth of #").into_iter().next()?;
    let (n, u) = c[0].split_once(' ').unwrap_or((c[0], ""));
    if Rat::parse(n).is_none() || !u.is_empty() && quod_area::unit::unit(u).is_none() { return None }
    let k: Vec<&str> = t.split(' ').filter_map(|w| ["half:2", "third:3", "quarter:4", "fifth:5", "sixth:6", "eighth:8", "tenth:10"].iter().find_map(|x| x.strip_prefix(w.to_lowercase().as_str())?.strip_prefix(':'))).collect();
    let [a, b] = k.as_slice() else { return None };
    Some(Said::from((format!("1/{a} * 1/{b} * {n}{}{u}", if u.is_empty() { "" } else { " " }), None)).by("asked", "a share of a share"))
}
/// "Share 84 sweets among 7 children". Money is left to those who write it as money, and what does not come out even to nobody.
fn dealt(t: &str) -> Option<Said> {
    let c = fits(t, "share|divide|split|deal # * equally|evenly among|between|with # (*)").into_iter().chain(fits(t, "share|divide|split|deal # * among|between # (*)")).next()?;
    let (a, b) = (c[0].parse::<u64>().ok()?, c[2].parse::<u64>().ok()?);
    let w = c[1].to_lowercase();
    if b == 0 || a % b != 0 || w.split(' ').count() > 2 || quod_area::unit::unit(&w).is_some() || ["euro", "dollar", "pound", "franc", "yen", "cent", "pence", "in", "ratio"].iter().any(|x| w.split(' ').any(|w| w.trim_end_matches('s') == *x)) { return None }
    Some(Said::from((format!("{a}/{b}"), None)).by("asked", "things that are shared"))
}
/// "The sale price of a 250 dollar coat with 35% off"
fn priced(t: &str) -> Option<Said> {
    let c = fits(t, "(what) (is) (the) (find) (calculate) sale|final|new|reduced|discounted price of|for (a|an|the|my) # dollar|dollars|euro|euros|pound|pounds (*) with|at|after (a|an) # off|discount").into_iter().next()?;
    let w = ["dollar", "euro", "pound"].iter().find(|w| t.to_lowercase().split(' ').any(|x| x.trim_end_matches('s') == **w))?;
    (Rat::parse(c[0]).is_some() && c[1].split(' ').count() < 4 && !c[1].contains(|c: char| c.is_ascii_digit()) && c[2].strip_suffix('%').is_some_and(|p| Rat::parse(p).is_some())).then(|| Said::from((format!("{} off {} {w}s", c[2], c[0]), None)).by("asked", "a price with something off"))
}
/// "checksum of isbn 978-0-306-40615-?"
fn check(t: &str) -> Option<Said> {
    let c = fits(t, "(what) (is) (find) (the) checksum|check-digit|check-number|last-digit|missing-digit (of|for|in) (the) isbn (number) *").into_iter().next()?;
    let d: String = c[0].trim_end_matches(['?', 'x', 'X', '_', '-', ' ']).chars().filter(|c| !matches!(c, '-' | ' ')).collect();
    (matches!(d.len(), 9 | 12) && d.bytes().all(|b| b.is_ascii_digit())).then(|| Said::from(format!("check digit of isbn {d}")).by("asked", "a check digit"))
}
/// "How many pints are in 3 UK gallons": whoever says UK once means the pints of the same country.
fn country(t: &str) -> Option<Said> {
    let low = t.to_lowercase();
    let w: Vec<&str> = low.split(' ').collect();
    let from = |x: &str| matches!(x, "uk" | "imperial" | "british");
    let ounce = |k: usize| matches!(w.get(k..k + 2), Some(["fl", "oz"] | ["fluid", "ounces" | "ounce"]));
    let measure = |k: usize| matches!(w[k].trim_end_matches([',', '?']), "gallon" | "gallons" | "pint" | "pints" | "quart" | "quarts") || ounce(k);
    let all: Vec<usize> = (0..w.len()).filter(|k| measure(*k)).collect();
    let (said, bare): (Vec<usize>, Vec<usize>) = all.iter().partition(|k| **k > 0 && from(w[**k - 1]));
    if said.len() != 1 || bare.len() != 1 || w.len() > 12 || w.iter().any(|x| matches!(*x, "us" | "american" | "u.s.")) { return None }
    let out: Vec<String> = w.iter().enumerate().map(|(k, x)| if k == bare[0] { format!("uk {x}") } else { x.to_string() }).collect();
    let name = w[bare[0]].trim_end_matches([',', '?']);
    let name = if ounce(bare[0]) { "fl oz" } else { name };
    Some(Said::from((out.join(" "), Some(format!("Both are measures of the United Kingdom here. The {name} of the United States have another size: write \"us {name}\" for them")))).by("asked", "one country"))
}
/// n in a limit is a whole number: sin(n pi) is 0 for each of them, though sin(x pi) goes up and down for ever. What that settles is put
/// in, and the rest is asked as before.
fn sequence(t: &str) -> Option<Said> {
    const FORMS: &[&str] = &[
        "(what) (is) (find) (calculate) (the) limit|lim (of) * as|when|if|for n|k|m goes|tends|approaches|to|-> (to) infinity|∞|oo (*)", "(what) (is) (find) (calculate) (the) limit (of) (the) sequence * (where|when|with|if|for) (n) (is) (even|odd)",
        "(does) (the) sequence * converge|converges (where|when|with|if|for) (n) (is) (even|odd)", "(is) (the) sequence * convergent (where|when|with|if|for) (n) (is) (even|odd)",
    ];
    let low = t.to_lowercase();
    if !["lim", "sequence"].iter().any(|w| low.contains(w)) { return None }
    let w: Vec<&str> = low.split(' ').collect();
    let even = match w.iter().filter(|w| matches!(**w, "even" | "odd")).collect::<Vec<_>>()[..] { [] => None, [x] => Some(*x == "even"), _ => return None };
    let c = FORMS.iter().flat_map(|p| fits(t, p)).find(|c| c.get(1).is_none_or(|r| r.is_empty() || matches!(r.to_lowercase().as_str(), "where n is even" | "where n is odd" | "for even n" | "for odd n" | "with n even" | "with n odd" | "n even" | "n odd" | "if n is even" | "if n is odd" | "when n is even" | "when n is odd" | "for n even" | "for n odd")))?;
    let e = crate::words::math(c[0])?;
    let v: Vec<String> = e.variables().iter().map(|v| v.to_string()).collect();
    let [n] = &v[..] else { return None };
    if !matches!(n.as_str(), "n" | "k" | "m") || crate::words::math(n)? == crate::words::math("x")? { return None }
    let whole = settled(&e, n, even);
    let asked = low.contains("sequence");
    if whole == e && !asked { return None }
    let mut text = whole.to_string();
    if text.contains("Pi") { text = text.replace("Pi", "pi") }
    let said = match even { Some(true) => ", and an even one", Some(false) => ", and an odd one", None => "" };
    Some(Said::from((format!("limit of {text} as {n} goes to infinity"), Some(format!("{n} is a whole number here{said}. For any real number in its place the limit can be another one, or there is none")))).by("asked", "a sequence"))
}
/// How often n occurs in a sum such as 2 n + 1, and the rest: both whole
fn linear(e: &quod_expr::Expr, n: &str) -> Option<(i64, i64)> {
    let int = |e: &quod_expr::Expr| e.as_rat().filter(|r| r.is_int()).and_then(|r| r.to_string().parse::<i64>().ok()).filter(|n| n.abs() < 1_000_000);
    if let Some(k) = int(e) { return Some((0, k)) }
    if e.to_string() == n { return Some((1, 0)) }
    match (e.head_name()?, e.args()) {
        ("Plus", a) => a.iter().try_fold((0, 0), |s, x| { let x = linear(x, n)?; Some((s.0 + x.0, s.1 + x.1)) }),
        ("Times", [a, b]) => { let (k, x) = int(a).map(|k| (k, b)).or_else(|| int(b).map(|k| (k, a)))?; let (p, q) = linear(x, n)?; Some((k * p, k * q)) }
        _ => None,
    }
}
fn settled(e: &quod_expr::Expr, n: &str, even: Option<bool>) -> quod_expr::Expr {
    use quod_expr::Expr;
    // (-1)^(a n + b): known if the exponent is even or odd for every n that is meant
    let sign = |(a, b): (i64, i64)| match (a % 2 == 0, even) { (true, _) => Some(b), (_, Some(true)) => Some(b), (_, Some(false)) => Some(a + b), _ => None }.map(|k| if k % 2 == 0 { 1i64 } else { -1 });
    // The times that pi occurs in the angle
    let turns = |a: &Expr| {
        let one = |x: &Expr| x.to_string() == "Pi";
        if let Some(f) = a.args_of("Times").filter(|f| f.iter().filter(|x| one(x)).count() == 1) { return linear(&Expr::call("Times", f.iter().filter(|x| !one(x)).cloned().collect()), n).or_else(|| match &f.iter().filter(|x| !one(x)).collect::<Vec<_>>()[..] { [x] => linear(x, n), _ => None }) }
        None
    };
    let args: Vec<Expr> = e.args().iter().map(|a| settled(a, n, even)).collect();
    let back = || if args[..] == *e.args() { e.clone() } else if let Some(h) = e.head_name() { crate::found::neat(&Expr::call(h, args.clone())) } else { e.clone() };
    match (e.head_name(), e.args()) {
        (Some("Sin" | "Tan"), [a]) if turns(a).is_some() => Expr::from(0i64),
        (Some("Cos"), [a]) => match turns(a) { Some(k) => sign(k).map_or_else(|| Expr::call("Power", vec![Expr::from(-1i64), Expr::call("Plus", vec![Expr::call("Times", vec![Expr::from(k.0), Expr::sym(n)]), Expr::from(k.1)])]), Expr::from), None => back() },
        (Some("Power"), [b, x]) if b.as_rat() == Some(Rat::from(-1)) => linear(x, n).and_then(sign).map_or_else(back, Expr::from),
        _ => back(),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn say(t: &str) -> String { match read(t) { Turn::To(s) => s.text, _ => "nothing".into() } }
    #[test]
    fn examples() {
        let (mut bad, mut n) = (vec![], 0);
        let mut row = "";
        for l in FILE.lines() {
            if let Some((q, a)) = l.strip_prefix("= ").and_then(|l| l.rsplit_once(" => ")) { n += 1; if say(q) != a { bad.push(format!("{q}: {}", say(q))) } row = ""; }
            else if let Some(q) = l.strip_prefix("! ") { if say(q) != "nothing" { bad.push(format!("{q}: {}", say(q))) } }
            else if l.contains(" => ") { row = l }
        }
        assert!(bad.is_empty() && row.is_empty() && n > 30, "{row}\n{}", bad.join("\n"));
    }
    #[test]
    fn n_is_a_whole_number() {
        for (q, a) in [("limit of sin(n pi) as n goes to infinity", "limit of 0 as n goes to infinity"), ("limit of (-1)^n as n to infinity where n is even", "limit of 1 as n goes to infinity"), ("limit of cos(2 pi n) as n tends to infinity", "limit of 1 as n goes to infinity"),
            ("limit of (-1)^(n+1) as n goes to infinity for odd n", "limit of 1 as n goes to infinity"), ("lim (-1)^(2n+1) as n -> infinity", "limit of -1 as n goes to infinity"), ("is the sequence 1/n convergent", "limit of 1/n as n goes to infinity"),
            // Nothing to settle, or no whole number
            ("limit of sin(x pi) as x goes to infinity", "nothing"), ("limit of (1 + 1/n)^n as n goes to infinity", "nothing"), ("limit of sin(n) as n goes to infinity", "nothing"), ("limit of sin(n pi) as n goes to 0", "nothing"), ("limit of sin(n pi/2) as n goes to infinity", "nothing")] { assert_eq!(say(q), a, "{q}") }
    }
    #[test]
    fn one_country() {
        for (q, a) in [("how many pints are in 3 uk gallons", "how many uk pints are in 3 uk gallons"), ("20 imperial fl oz in pints", "20 imperial fl oz in uk pints"), ("3 uk gallons in us pints", "nothing"), ("3 gallons in pints", "nothing"), ("3 uk gallons in litres", "nothing")] { assert_eq!(say(q), a, "{q}") }
    }
    #[test]
    fn a_year_ends() {
        for (q, out) in [("day 366 of 2027", true), ("day 0 of 2028", true), ("what is day 366 of 2028", false), ("day 365 of the year 2027", false)] { assert_eq!(beyond(q).is_some(), out, "{q}") }
    }
    #[test]
    fn clocks_and_check_digits() {
        for (q, a) in [("what time is it in tokyo when it is 9 am in berlin in july", "9 am on 15 july in berlin in tokyo"), ("what time is it in tokyo when it is 9 am in berlin", "nothing"), ("checksum of isbn 978-0-306-40615-?", "check digit of isbn 978030640615"), ("checksum of isbn 978", "nothing"), ("what is the sale price of a 250 dollar coat with 35% off", "35% off 250 dollars"), ("final price of a 40 euro book after a 10% discount", "10% off 40 euros"), ("final price of a 40 euro book with 2 off", "nothing"), ("share 84 sweets among 7 children", "84/7"), ("share 85 sweets among 7 children", "nothing"), ("split 84 euros between 7 people", "nothing"), ("what is half of a third of 60", "1/2 * 1/3 * 60"), ("a quarter of a half of 3 km", "1/4 * 1/2 * 3 km"), ("half of a third of the people", "nothing"), ("ratio of 3 kg to 50 cm", "nothing"), ("day 366 of 2028", "January 1, 2028 + 365 days")] { assert_eq!(say(q), a, "{q}") }
    }
    #[test]
    fn a_word_before_code() {
        for (q, a) in [("solve Abs[x] < 3", "Reduce[Abs[x] < 3, x]"), ("solve Sqrt[x] = 2", "Solve[Sqrt[x] == 2, x]"), ("factor Sin[x]^2 - 1", "Factor[Sin[x]^2 - 1]"), ("integrate Exp[-x^2] from 0 to Infinity", "Integrate[Exp[-x^2], {x, 0, Infinity}]"),
            ("differentiate Sin[a x]", "D[Sin[a x], x]"), ("integrate x^2 over [0, 3]", "nothing"), ("solve x^2 = 4", "nothing"), ("Solve[x == 2, x]", "nothing"), ("simplify Sin[x]^2 please now", "nothing"), ("solve Sin[x]", "nothing")] { assert_eq!(say(q), a, "{q}") }
    }
}
