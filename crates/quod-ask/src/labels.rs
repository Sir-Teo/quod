//! Values with their names beside them, as people write down a year or a week: "sales jan: 120, feb: 150, mar: 90, average".
use crate::numbers::plain;
use crate::rates::one;
use crate::teller::Pair;
use quod_num::Rat;

const DAYS: [&str; 14] = ["monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday", "mon", "tue", "wed", "thu", "fri", "sat", "sun"];
const MONTHS: [&str; 23] = ["january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december", "jan", "feb", "mar", "apr", "jun", "jul", "aug", "sep", "oct", "nov", "dec"];
fn year(w: &str) -> Option<i64> {
    w.parse().ok().filter(|_| w.len() == 4 && w.starts_with(['1', '2']))
}
/// The words before the values, the values with their names, and the words behind them
fn taken(t: &str) -> Option<(String, Vec<(String, Rat)>, String)> {
    let mut v: Vec<(String, Rat)> = vec![];
    let (mut head, mut tail) = (String::new(), String::new());
    // "sells 240 rolls on Monday, 180 on Tuesday and 300 on Wednesday. How many on average?"
    if t.contains(" on ") {
        let (told, asks) = t.split_once(". ")?;
        let days: Vec<&str> = told.split([',', ' ']).filter(|w| DAYS.contains(w)).collect();
        let heads: Vec<(String, Rat, String)> = told.replace(", and ", ", ").replace(" and ", ", ").split(", ").map(|p| {
            let (a, day) = p.rsplit_once(" on ")?;
            let w: Vec<&str> = a.split(' ').collect();
            let at = w.iter().position(|w| w.starts_with(|c: char| c.is_ascii_digit()))?;
            Some((w[..at].join(" "), crate::numbers::rational(w[at])?, format!("{} {day}", w[at + 1..].join(" "))))
        }).collect::<Option<_>>()?;
        // The first may name what is counted, and the others only say how many of it
        let own = heads.iter().enumerate().all(|(k, h)| { let w: Vec<&str> = h.2.split_whitespace().collect(); w.last().is_some_and(|d| DAYS.contains(d)) && (w.len() == 1 || k == 0 && w.len() == 2) && (k == 0 || h.0.is_empty()) });
        let asks = asks.trim_end_matches(['?', '.', ' ']).replace("on average", "average");
        let quiet = |w: &str| matches!(w, "a" | "the" | "shop" | "baker" | "bakery" | "he" | "she" | "they" | "we" | "i" | "sells" | "sold" | "sell" | "had" | "has" | "made" | "ran" | "walked" | "drove" | "earned" | "read");
        return (own && days.len() == heads.len() && heads.len() > 1 && heads[0].0.split_whitespace().all(quiet)).then(|| (String::new(), heads.iter().map(|h| (h.2.rsplit(' ').next().unwrap_or("").to_string(), h.1.clone())).collect(), asks));
    }
    let parts: Vec<&str> = t.split([',', ';']).map(str::trim).filter(|p| !p.is_empty()).collect();
    for (k, p) in parts.iter().enumerate() {
        let p = p.strip_prefix("and ").unwrap_or(p).replace(':', ": ");
        let w: Vec<&str> = p.split_whitespace().collect();
        // The value stands behind the last name, and what follows it is the question
        let at = (1..w.len()).find(|k| w[*k].starts_with(|c: char| c.is_ascii_digit()) && (w[k - 1].ends_with(':') || DAYS.contains(&w[k - 1]) || MONTHS.contains(&w[k - 1])));
        let Some(at) = at else {
            // "..., total"
            if k + 1 == parts.len() && v.len() > 1 && !p.contains(|c: char| c.is_ascii_digit()) && tail.is_empty() { tail = p.trim().into(); continue }
            return None;
        };
        if !tail.is_empty() || k > 0 && at != 1 { return None }
        if k == 0 { head = w[..at - 1].join(" ") }
        let n = crate::numbers::rational(w[at])?;
        v.push((w[at - 1].trim_end_matches(':').to_string(), n));
        tail = w[at + 1..].join(" ");
    }
    // "a: 3, b: 4" may be letters of a formula
    let named = |x: &str| x.len() > 1 && x.chars().all(|c| c.is_alphabetic() || c == '-') || year(x).is_some();
    (v.len() > 1 && v.iter().all(|x| named(&x.0)) && !head.contains(|c: char| c.is_ascii_digit())).then_some((head, v, tail))
}
pub fn read(t: &str) -> Option<Pair> {
    let t = t.to_lowercase();
    let (head, v, tail) = taken(&t)?;
    let list = v.iter().map(|x| plain(&x.1)).collect::<Vec<_>>().join(", ");
    let years: Option<Vec<i64>> = v.iter().map(|x| year(&x.0)).collect();
    let row = years.as_ref().is_none_or(|y| y.windows(2).all(|w| w[1] == w[0] + 1));
    let ask = format!("{head} {tail}").replace("per cent", "percent");
    let w: Vec<&str> = ask.split(' ').filter(|w| !matches!(*w, "" | "what" | "is" | "was" | "the" | "a" | "in" | "of" | "how" | "my" | "our" | "for" | "are" | "this" | "these" | "all" | "please" | "were" | "calculate" | "find" | "give" | "me" | "from" | "to" | "year" | "yearly" | "annual" | "per" | "by" | "month" | "week" | "day" | "monthly")).collect();
    // One word more is the name of what was counted: "visitors", "sales"
    const KNOWN: &str = "total sum altogether average mean median growth increase change decrease percent percentage % highest lowest largest smallest maximum minimum max min most least best worst forecast next predict range chart graph plot bar line rate much many did it they grow growing";
    let (asks, names): (Vec<&str>, Vec<&str>) = w.iter().partition(|w| KNOWN.split(' ').any(|k| k == **w));
    let has = |l: &[&str]| asks.iter().any(|a| l.contains(a));
    // The year that is wanted may be the one that comes next
    let next = years.as_ref().map(|y| y[y.len() - 1] + 1);
    let names: Vec<&str> = names.into_iter().filter(|n| year(n).is_none() || year(n) != next || !asks.contains(&"forecast") && !asks.contains(&"predict")).collect();
    if names.len() > 2 || names.iter().any(|n| !n.chars().all(char::is_alphabetic) || matches!(*n, "not" | "without" | "except" | "only" | "both")) { return None }
    let note = |t: &str| Some(t.to_string());
    let percent = has(&["percent", "percentage", "%", "growth", "rate"]);
    if has(&["forecast", "next", "predict"]) {
        return (row && names.len() < 2 && v.len() > 2).then(|| (format!("forecast {list}"), next.map(|y| format!("The next value is the one for {y}"))));
    }
    if has(&["growth", "increase", "change", "decrease", "grow", "growing"]) {
        let step = |k: usize| (v[k + 1].1.clone() - v[k].1.clone()).clone();
        if v.len() == 2 { return Some((if percent || !has(&["much", "many"]) { format!("percent change from {} to {}", plain(&v[0].1), plain(&v[1].1)) } else { plain(&step(0)) }, note(&format!("From {} to {}", v[0].0, v[1].0)))) }
        if v.iter().any(|x| x.1.is_zero()) { return None }
        let each = (0..v.len() - 1).map(|k| format!("\"{} to {}\" -> {}", v[k].0, v[k + 1].0, if percent { format!("N[100*({})/({}), 4]", step(k), v[k].1) } else { plain(&step(k)) })).collect::<Vec<_>>().join(", ");
        return Some((format!("{{{each}}}"), note(if percent { "Each in percent of the value before it" } else { "How much each is above the one before it" })));
    }
    let end = |top: bool| v.iter().reduce(|a, b| if (b.1 > a.1) == top && b.1 != a.1 { b } else { a });
    let said = match () {
        _ if has(&["total", "sum", "altogether"]) => format!("sum of {list}"),
        _ if has(&["average", "mean"]) => format!("mean of {list}"),
        _ if has(&["median"]) => format!("median of {list}"),
        _ if has(&["range"]) => format!("range of {list}"),
        _ if has(&["highest", "largest", "maximum", "max", "most", "best"]) => return end(true).map(|x| (format!("max of {list}"), note(&format!("This is {}", one(&x.0))))),
        _ if has(&["lowest", "smallest", "minimum", "min", "least", "worst"]) => return end(false).map(|x| (format!("min of {list}"), note(&format!("This is {}", one(&x.0))))),
        _ => return None,
    };
    (asks.len() < 3).then_some((said, None))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_name_beside_each_value() {
        for (q, a) in [
            ("sales jan: 120, feb: 150, mar: 90 average", "mean of 120, 150, 90"), ("monday 5, tuesday 8, wednesday 2 total", "sum of 5, 8, 2"), ("visitors 2021: 340, 2022: 410 increase in percent", "percent change from 340 to 410"),
            ("2021: 340, 2022: 410, 2023: 455 growth per year", "{\"2021 to 2022\" -> N[100*(70)/(340), 4], \"2022 to 2023\" -> N[100*(45)/(410), 4]}"), ("visitors 2021: 340, 2022: 410, 2023: 455, forecast", "forecast 340, 410, 455"), ("visitors 2021: 340, 2022: 410, 2023: 440 forecast 2024", "forecast 340, 410, 440"), ("A shop sells 240 rolls on Monday, 180 on Tuesday and 300 on Wednesday. How many on average?", "mean of 240, 180, 300"), ("total of mon: 3.5, tue: 4", "sum of 3.5, 4"),
        ] {
            assert_eq!(read(q).map(|x| x.0).as_deref(), Some(a), "{q}");
        }
        for q in ["a: 3, b: 4 total", "2021: 340, 2022: 410", "total without sundays monday 5, tuesday 8", "2021: 340, 2023: 410, 2024: 450 forecast", "2021: 340, 2022: 410, 2023: 440 forecast 2030", "16:9, 4:3 average", "monday 5, 8, wednesday 2 total"] {
            assert_eq!(read(q), None, "{q}");
        }
    }
}
