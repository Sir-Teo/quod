//! What people type: so many of so many, two of these, what was believed before, shares, results of tests.
use quod_area::{draw, fold, unit};
use quod_expr::Expr;
use quod_num::Rat;

pub fn s(t: impl Into<String>) -> Expr {
    Expr::str(t)
}
pub fn rule(a: &str, b: Expr) -> Expr {
    Expr::call("Rule", vec![s(a), b])
}
pub fn list(v: Vec<Expr>) -> Expr {
    Expr::list(v)
}
pub fn call(n: &str, v: Vec<Expr>) -> Expr {
    Expr::call(n, v)
}
pub fn num(e: &Expr) -> Option<f64> {
    draw::num(e)
}
pub fn rat(e: &Expr) -> Rat {
    e.as_rat().or_else(|| Rat::from_f64(e.as_real()?)).unwrap_or_else(Rat::zero)
}
pub fn at(e: &Expr, k: usize) -> Expr {
    e.at(k).unwrap_or_else(|| Expr::from(0))
}
/// 81.6%, and near the ends no rounding to 0% or 100%.
pub fn percent(x: f64) -> String {
    let fine = |x: f64| { let t = format!("{x:.*}", if x >= 10.0 { 1 } else if x >= 1.0 { 2 } else { 3 }); if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.').to_string() } else { t } };
    match 100.0 * x {
        p if p <= 0.0 => "0%".into(),
        p if p >= 100.0 => "100%".into(),
        p if p < 0.01 => "less than 0.01%".into(),
        p if p > 99.99 => "more than 99.99%".into(),
        // 99.96 is not 100
        p if p > 99.0 => format!("{}%", format!("{:.2}", if p > 99.985 { 99.98 } else { p }).trim_end_matches('0').trim_end_matches('.')),
        p => format!("{}%", fine(p)),
    }
}
const NUMBERS: [&str; 13] = ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];
/// 7, seven, no, 1,200
pub fn whole(t: &str) -> Option<i64> {
    let t = t.trim();
    if matches!(t, "no" | "none") { return Some(0) }
    NUMBERS.iter().position(|n| *n == t).map(|k| k as i64).or_else(|| unit::exact(&t.replace(',', ""))?.as_i64()).filter(|n| (0..=1_000_000_000).contains(n))
}
/// A plain number of any size, without a unit.
pub fn exact(t: &str) -> Option<Rat> {
    unit::exact(t.trim())?.as_rat()
}

// ---------- so many of so many ----------
/// The noun behind a number: heads, successes, visitors. A word that says something else, "7 percent of 10", is none.
fn noun(w: &str) -> bool {
    !w.is_empty() && w.chars().all(|c| c.is_alphabetic() || c == '-') && !["percent", "and", "or", "plus", "minus", "times", "than", "per", "from", "to", "by", "is", "chance"].contains(&w)
}
/// "7 heads": the number, and what comes behind it.
fn counted(t: &str) -> Option<(i64, String)> {
    let mut w = t.trim().splitn(2, ' ');
    let n = whole(w.next()?)?;
    let rest = w.next().unwrap_or("").trim().to_string();
    (rest.split_whitespace().count() < 4 && rest.split_whitespace().all(noun)).then_some((n, rest))
}
const NO: &[&str] = &["tail", "tails", "failure", "failures", "miss", "misses", "loss", "losses", "lost", "no", "nos", "failed", "defeats", "negative", "bad", "blue"];
/// 7 of 10, 7 heads in 10 flips, 7 heads and 3 tails, 7/10, 10 flips with 7 heads: `{7, 10}`.
pub fn seen(t: &str) -> Option<Expr> {
    let t = fold(t.trim()).replace(',', "");
    let t = t.trim_start_matches("a coin ").trim_start_matches("the coin ").trim_start_matches("my coin ").trim_start_matches("i got ").trim_start_matches("i saw ").trim_start_matches("got ").trim_start_matches("after ").trim_start_matches("seeing ").trim_end_matches(" times").trim();
    let make = |k: i64, n: i64| Some(list(vec![Expr::from(k), Expr::from(n)])).filter(is_seen);
    if t.contains('/') && !t.contains(' ') {
        let (a, b) = t.split_once('/')?;
        let (a, b) = (whole(a)?, whole(b)?);
        // 1/2 is a number, 12/100 are visitors
        return if b < 10 { None } else { make(a, b) };
    }
    for w in [" out of ", " of the ", " of ", " from ", " in ", " among "] {
        if let Some((a, b)) = t.split_once(w) {
            let ((k, _), (n, y)) = (counted(a)?, counted(b)?);
            // "3 tails in 10 flips" speaks about tails, which is as good a yes as heads
            if ["day", "week", "month", "year", "hour", "minute"].iter().any(|u| y.starts_with(u)) { return None }
            return make(k, n);
        }
    }
    for w in [" and ", " with ", " "] {
        for (k, _) in t.match_indices(w) {
            let (Some((a, x)), Some((b, y))) = (counted(&t[..k]), counted(&t[k + w.len()..])) else { continue };
            let (x, y) = (x.split_whitespace().next().unwrap_or("").to_string(), y.split_whitespace().next().unwrap_or("").to_string());
            if x.is_empty() || y.is_empty() { continue }
            if ["flips", "tosses", "throws", "tries", "trials", "attempts", "shots", "games"].contains(&&x[..]) && w == " with " { return make(b, a) }
            if NO.contains(&&y[..]) && !NO.contains(&&x[..]) { return make(a, a.checked_add(b)?) }
            if NO.contains(&&x[..]) && !NO.contains(&&y[..]) { return make(b, a.checked_add(b)?) }
        }
    }
    None
}
pub fn is_seen(e: &Expr) -> bool {
    let v = |k| e.at(k).and_then(|x| x.as_i64());
    e.is_list() && e.len() == 2 && matches!((v(0), v(1)), (Some(a), Some(b)) if a >= 0 && a <= b && b <= 1_000_000_000)
}
pub fn said_seen(e: &Expr) -> String {
    format!("{} of {}", at(e, 0), at(e, 1))
}
/// 12 of 100 against 18 of 110, also with names: a: 12 of 100, b: 18 of 110.
pub fn pair(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let one = |p: &str| {
        let p = p.trim().trim_end_matches([',', ';', '.']);
        let named = p.split_once([' ', ':']).and_then(|(w, r)| { let r = r.trim_start(); (["page", "design", "drug", "button", "option", "ad", "treatment", "campaign", "product", "player", "model"].contains(&w) && r.starts_with(['a', 'b'])).then_some(r) });
        let p = named.unwrap_or(p);
        let p = ["version a", "version b", "variant a", "variant b", "group a", "group b", "a has", "b has", "a had", "b had", "a got", "b got", "a", "b"].iter().find_map(|w| p.strip_prefix(w).filter(|r| r.starts_with([' ', ':', '=']))).unwrap_or(p);
        seen(p.trim_start_matches([':', '=', ' ']))
    };
    for by in [" versus ", " vs. ", " vs ", " against ", " compared with ", " compared to ", "; ", " and ", ", ", " or "] {
        for (k, _) in t.match_indices(by) {
            if let (Some(a), Some(b)) = (one(&t[..k]), one(&t[k + by.len()..])) { return Some(list(vec![a, b])) }
        }
    }
    None
}
pub fn is_pair(e: &Expr) -> bool {
    e.is_list() && e.len() == 2 && e.args().iter().all(is_seen)
}
pub fn said_pair(e: &Expr) -> String {
    format!("A {} against B {}", said_seen(&at(e, 0)), said_seen(&at(e, 1)))
}

// ---------- before ----------
/// uniform, Jeffreys, beta(2, 2), 5 of 10 (seen before): the two numbers of a beta curve.
pub fn prior(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let t = t.trim_start_matches("a ").trim_start_matches("an ").trim_start_matches("the ").trim_end_matches(" one").trim_end_matches(" distribution").trim();
    let two = |a: Rat, b: Rat| Some(list(vec![Expr::rat(a), Expr::rat(b)])).filter(is_prior);
    match t {
        "uniform" | "flat" | "even" | "no" | "uninformative" | "noninformative" | "non-informative" | "laplace" | "bayes" | "bayes-laplace" | "equal" => return two(Rat::one(), Rat::one()),
        "jeffreys" | "jeffrey's" | "jeffreys'" => return two(Rat::frac(1, 2), Rat::frac(1, 2)),
        _ => {}
    }
    let r = t.strip_prefix("beta")?.trim();
    let r = r.strip_prefix('(').and_then(|r| r.strip_suffix(')')).or_else(|| r.strip_prefix('[')?.strip_suffix(']')).unwrap_or(r);
    let (a, b) = r.split_once(',').or_else(|| r.trim().split_once(' '))?;
    two(exact(a)?, exact(b)?)
}
pub fn is_prior(e: &Expr) -> bool {
    e.is_list() && e.len() == 2 && e.args().iter().all(|x| num(x).is_some_and(|x| (0.001..=1e9).contains(&x)))
}
pub fn said_prior(e: &Expr) -> String {
    let one = |k| num(&at(e, k)).unwrap_or(0.0);
    if one(0) == 1.0 && one(1) == 1.0 { "uniform".into() } else { format!("beta({}, {})", at(e, 0), at(e, 1)) }
}

// ---------- shares ----------
/// 30%, 0.3, 1/6, 1 in 100
pub fn share(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let r = match &t[..] {
        "half" | "one half" | "50/50" | "fifty fifty" | "even" => Rat::frac(1, 2),
        t => match ["%", " percent", " per cent"].iter().find_map(|w| t.strip_suffix(w)) {
            Some(n) => &exact(n)? / &Rat::from(100),
            None => match t.split_once(" in ") { Some((a, b)) => { let b = whole(b)?; if b == 0 { return None } &Rat::from(whole(a)?) / &Rat::from(b) } None => exact(t)? },
        },
    };
    Some(Expr::rat(r)).filter(is_share)
}
pub fn is_share(e: &Expr) -> bool {
    e.is_number() && num(e).is_some_and(|x| (0.0..=1.0).contains(&x))
}
pub fn said_share(e: &Expr) -> String {
    num(e).map_or(e.to_string(), |x| if x == 0.0 || x == 1.0 || (0.0001..=0.99).contains(&x) { percent(x) } else { e.to_string() })
}
/// 50%, 30% and 20%
pub fn shares(t: &str) -> Option<Expr> {
    let t = t.trim().trim_start_matches('{').trim_end_matches('}').replace(", and ", ", ").replace(" and ", ", ").replace(" / ", ", ");
    let parts: Vec<&str> = if t.contains(',') { t.split(',').collect() } else { t.split_whitespace().collect() };
    Some(list(parts.into_iter().map(share).collect::<Option<_>>()?)).filter(is_shares)
}
pub fn is_shares(e: &Expr) -> bool {
    e.is_list() && (2..=100).contains(&e.len()) && (0..e.len()).all(|k| is_share(&at(e, k)))
}
pub fn said_shares(e: &Expr) -> String {
    (0..e.len()).map(|k| said_share(&at(e, k))).collect::<Vec<_>>().join(", ")
}
/// Above 50%, below 0.1, between 40% and 60%: from where to where.
pub fn claim(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let t = t.trim_start_matches("is ").trim_start_matches("lies ").trim();
    let after = |all: &[&str]| all.iter().filter_map(|w| t.strip_prefix(w)).find_map(|r| share(r.trim()));
    let (zero, one) = (Expr::from(0), Expr::from(1));
    let (a, b) = if let Some(x) = after(&["above", "over", "more than", "greater than", "larger than", "higher than", "bigger than", "at least", "better than", ">=", ">"]) { (x, one) }
        else if let Some(x) = after(&["below", "under", "less than", "smaller than", "lower than", "at most", "worse than", "<=", "<"]) { (zero, x) }
        else {
            let (a, b) = t.strip_prefix("between ").and_then(|r| r.split_once(" and ")).or_else(|| t.strip_prefix("from ").unwrap_or(t).split_once(" to "))?;
            // "between 40 and 60%" gives the unit once
            let b = b.trim();
            let a = if b.ends_with('%') && !a.contains('%') { format!("{}%", a.trim()) } else { a.to_string() };
            (share(&a)?, share(b)?)
        };
    Some(list(vec![a, b])).filter(is_claim)
}
pub fn is_claim(e: &Expr) -> bool {
    e.is_list() && e.len() == 2 && e.args().iter().all(is_share) && num(&at(e, 0)) < num(&at(e, 1))
}
pub fn said_claim(e: &Expr) -> String {
    let (a, b) = (at(e, 0), at(e, 1));
    match (num(&a), num(&b)) { (Some(0.0), _) => format!("below {}", said_share(&b)), (_, Some(1.0)) => format!("above {}", said_share(&a)), _ => format!("between {} and {}", said_share(&a), said_share(&b)) }
}

// ---------- tests one after the other ----------
/// two positive tests; positive, then negative: a list of yes and no.
pub fn results(t: &str) -> Option<Expr> {
    let t = fold(t.trim()).replace(" in a row", "").replace(" one after the other", "").replace("test results", "tests").replace(" results", " tests").replace(" result", " test");
    let word = |w: &str| match w { "positive" | "yes" | "pos" | "+" | "positives" => Some(true), "negative" | "no" | "neg" | "-" | "negatives" => Some(false), _ => None };
    let many = |w: &str| match w { "a" => Some(1), "twice" => Some(2), "both" => Some(2), "double" => Some(2), w => whole(w).filter(|n| (1..=20).contains(n)) };
    let (mut v, mut n) = (vec![], None);
    for w in t.split(|c: char| c == ',' || c.is_whitespace()).filter(|w| !w.is_empty()) {
        if let Some(yes) = word(w) { v.extend(std::iter::repeat_n(yes, n.take().unwrap_or(1) as usize)); } else if matches!(w, "second" | "third") {
            // "first positive, second negative" counts them; "a second positive test" speaks of two
            let k = if w == "second" { 2 } else { 3 };
            if v.len() != k - 1 { n = Some(k as i64) }
        } else if let Some(k) = many(w) {
            // "positive twice"
            if w == "twice" && !v.is_empty() { let l = *v.last()?; v.push(l) } else { n = Some(k) }
        } else if !["then", "and", "test", "tests", "tested", "first", "the", "is", "was", "were", "are", "my", "came", "back", "one", "independent", "i", "another"].contains(&w) { return None }
    }
    if v.is_empty() || n.is_some() || v.len() > 20 { return None }
    Some(list(v.into_iter().map(|y| s(if y { "positive" } else { "negative" })).collect()))
}
pub fn is_results(e: &Expr) -> bool {
    e.is_list() && (1..=20).contains(&e.len()) && e.args().iter().all(|r| matches!(r.as_str(), Some("positive" | "negative")))
}
pub fn said_results(e: &Expr) -> String {
    e.args().iter().filter_map(Expr::as_str).collect::<Vec<_>>().join(", then ")
}

// ---------- amounts ----------
/// 5.2 ± 0.3, 100 with a spread of 15: the middle and the standard deviation.
pub fn near(t: &str) -> Option<Expr> {
    let t = fold(t.trim()).replace("+/-", "±").replace("+-", "±").replace("plus or minus", "±").replace("plus minus", "±");
    let t = t.trim_start_matches("mean ").trim_start_matches("n(").trim_end_matches(')');
    let (a, b) = [" with a standard deviation of ", " with standard deviation ", " with a spread of ", " with sd ", " sd ", "±"].iter().find_map(|w| t.split_once(w))?;
    let (a, b) = (exact(a.trim().trim_end_matches(','))?, exact(b)?);
    Some(list(vec![Expr::rat(a), Expr::rat(b)])).filter(is_near)
}
pub fn is_near(e: &Expr) -> bool {
    e.is_list() && e.len() == 2 && num(&at(e, 0)).is_some() && num(&at(e, 1)).is_some_and(|x| x > 0.0)
}
pub fn said_near(e: &Expr) -> String {
    format!("{} ± {}", dec(&at(e, 0)), dec(&at(e, 1)))
}
pub fn dec(e: &Expr) -> String {
    e.as_rat().map_or_else(|| e.to_string(), |r| if r.is_int() { r.to_string() } else { quod_area::forms::figure(r.to_f64()) })
}
/// 5, 7, 8; {5, 7, 8}; c(5, 7, 8)
pub fn values(t: &str) -> Option<Expr> {
    let t = t.trim();
    let t = t.strip_prefix("c(").and_then(|r| r.strip_suffix(')')).or_else(|| t.strip_prefix('{')?.strip_suffix('}')).unwrap_or(t).replace(" and ", ", ");
    let parts: Vec<&str> = if t.contains(',') { t.split(',').map(str::trim).filter(|p| !p.is_empty()).collect() } else { t.split_whitespace().collect() };
    Some(list(parts.into_iter().map(|p| exact(p).map(Expr::rat)).collect::<Option<_>>()?)).filter(is_values)
}
pub fn is_values(e: &Expr) -> bool {
    e.is_list() && (2..=100_000).contains(&e.len()) && (0..e.len()).all(|k| num(&at(e, k)).is_some())
}
pub fn said_values(e: &Expr) -> String {
    let v: Vec<String> = (0..e.len().min(12)).map(|k| dec(&at(e, k))).collect();
    if e.len() > 12 { format!("{}, ... ({} values)", v.join(", "), e.len()) } else { v.join(", ") }
}
/// 3 in 5 years: how many, and in how much time.
pub fn events(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let (a, b) = [" in the last ", " in ", " over ", " within ", " during "].iter().find_map(|w| t.split_once(w))?;
    let (n, _) = counted(a)?;
    let mut w = b.split_whitespace();
    let (first, unit_) = (w.next()?, w.next());
    let time = whole(first)?;
    let u = match unit_?.trim_end_matches('s') { "year" => "yr", "month" => "months", "week" => "weeks", "day" => "d", "hour" => "h", "minute" => "min", _ => return None };
    if w.next().is_some() { return None }
    Some(list(vec![Expr::from(n), call("Quantity", vec![Expr::from(time), s(u)])])).filter(is_events)
}
pub fn is_events(e: &Expr) -> bool {
    let time = |t: &Expr| match t.args_of("Quantity") { Some([n, _]) => unit::is(&call("Quantity", vec![Expr::from(1), t.args()[1].clone()])) && num(n).is_some_and(|x| x > 0.0), _ => num(t).is_some_and(|x| x > 0.0) };
    e.is_list() && e.len() == 2 && at(e, 0).as_i64().is_some_and(|n| (0..=1_000_000).contains(&n)) && time(&at(e, 1))
}
/// The amount of time and the word for one unit of it.
pub fn time_of(e: &Expr) -> (Expr, String) {
    match e.args_of("Quantity") {
        Some([n, u]) => (n.clone(), match u.as_str().unwrap_or("") { "yr" | "a" | "y" | "years" | "year" => "year", "d" | "days" | "day" => "day", "h" | "hours" | "hour" => "hour", "min" | "minutes" => "minute", "weeks" | "week" | "wk" => "week", "months" | "month" | "mo" => "month", u => u }.to_string()),
        _ => (e.clone(), "unit of time".into()),
    }
}
pub fn said_events(e: &Expr) -> String {
    let (n, u) = time_of(&at(e, 1));
    format!("{} in {n} {u}{}", at(e, 0), if num(&n) == Some(1.0) { "" } else { "s" })
}
