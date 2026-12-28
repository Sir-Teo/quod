//! Sentences as people type them: the facts first and the question last, two things side by side, a number that is told and
//! not named, and "how do I ..." without any numbers. Each becomes a plain question that a reader answers, with every fact in
//! it, or a rule in words.
use crate::found::*;
use crate::page::*;
use crate::words::{fits, has_word, try_fit};
use quod_area::unit;

fn number(t: &str) -> bool {
    crate::numbers::rational(t.trim_start_matches(['$', '€', '£'])).is_some()
}
fn digit(t: &str) -> bool {
    t.contains(|c: char| c.is_ascii_digit())
}
fn lone(t: &str) -> bool {
    !t.contains(' ')
}
/// Without the article and without what an amount was paid in: 200 of 200 euros.
fn amount(t: &str) -> Option<String> {
    let mut w: Vec<&str> = t.split(' ').filter(|w| !matches!(w.to_lowercase().as_str(), "euros" | "euro" | "dollars" | "dollar" | "bucks" | "pounds" | "quid")).collect();
    if w.first() == Some(&"a") {
        w.remove(0);
    }
    match w[..] {
        [n] if number(n) => Some(n.trim_start_matches(['$', '€', '£']).to_string()),
        _ => None,
    }
}

// ---------- two things side by side ----------
/// What somebody wants to know who asks which one is longer. The first that both of them have is taken.
const MORE: &[(&str, &[&str])] = &[
    ("longer shorter longest", &["length"]),
    ("higher taller lower highest tallest", &["height"]),
    ("bigger larger smaller biggest largest smallest", &["area", "mean radius", "radius"]),
    ("heavier lighter heaviest lightest", &["mass", "atomic weight"]),
    ("denser", &["density"]),
    ("hotter warmer colder cooler", &["temperature"]),
    ("deeper", &["depth"]),
    ("faster slower", &["speed"]),
];
fn compared(t: &str, add: &mut dyn FnMut(String)) {
    // 12 oz for $3 or 1 lb for $3.80: each is an amount and a price, and the second may leave out of what
    if let Some(c) = try_fit(t, &["(which|what) (is) (the) (cheaper|better) (deal|offer|value|buy) * for * or|vs|versus * for *", "(is) * for * or|vs|versus * for * (better|cheaper) (deal|offer|value)"], |c| (number(c[1]) && number(c[3]) && digit(c[0]) && digit(c[2])).then(|| c.to_vec())) {
        let what = if number(c[2]) { c[0].split_once(' ').filter(|(n, _)| number(n)).map_or(String::new(), |x| format!(" {}", x.1)) } else { String::new() };
        add(format!("which is cheaper {} for {} or {}{what} for {}", c[0], c[1], c[2], c[3]));
        return;
    }
    if t.contains('=') {
        return;
    }
    let two = "vs|versus|or|and|compared-to|compared-with|against";
    let pairs = [
        format!("(who|which|what|whats) (one|thing|is|has|are) (is|the) * * {two} *"),
        format!("(is) * {two} * (which|who|what|whats) (one) (is|has|are) (the) *"),
        "is|are|was * * than *".to_string(),
    ];
    for (k, p) in pairs.iter().enumerate() {
        for c in fits(t, p) {
            let (word, a, b) = match k { 0 => (c[0], c[1], c[2]), 1 => (c[2], c[0], c[1]), _ => (c[1], c[0], c[2]) };
            let a = a.trim_start_matches(", ");
            if number(a) && number(b) && matches!(word, "bigger" | "larger" | "greater" | "smaller" | "more" | "less") {
                add(format!("which is {word} {a} or {b}"));
            }
            for what in MORE.iter().filter(|m| m.0.split(' ').any(|w| w.eq_ignore_ascii_case(word))).flat_map(|m| m.1) {
                add(format!("{what} of {a} and {b}"));
            }
            match word {
                "closer to the sun" | "nearer to the sun" | "further from the sun" | "farther from the sun" => add(format!("distance from the sun of {a} and {b}")),
                "more people" | "more inhabitants" | "a larger population" | "a bigger population" => add(format!("population of {a} and {b}")),
                _ => {}
            }
        }
    }
    for c in fits(t, "(compare) * vs|versus|compared-to|compared-with|or|and *") {
        let (a, b) = (c[0], c[1]);
        if !t.contains(" vs ") && !t.contains(" versus ") && !t.contains("compared") && !t.starts_with("compare ") || digit(a) && digit(b) {
            continue;
        }
        // nile vs amazon length
        if let Some((b, what)) = b.rsplit_once(' ') {
            let what = if what.eq_ignore_ascii_case("size") { &["area", "mean radius"][..] } else { &[what][..] };
            what.iter().for_each(|w| add(format!("{w} of {a} and {b}")));
        }
        ["height", "length", "mean radius", "area"].iter().for_each(|w| add(format!("{w} of {a} and {b}")));
    }
}

// ---------- the facts first ----------
/// Before the facts, without a meaning of its own.
const TELLS: &[&str] = &["i have got ", "i have ", "i've got ", "i got ", "we have ", "there is ", "it is ", "i am ", "i'm ", "im ", "my ", "the ", "a ", "an ", "if ", "given ", "with "];
const EMPTY: &[&str] = &["is", "are", "the", "a", "an", "it", "its", "that", "this", "does", "do", "i", "you", "we", "will", "would", "be", "my", "in", "there", "flows", "flow", "have", "has", "get", "need", "me"];
fn told(t: &str, add: &mut dyn FnMut(String)) {
    let w: Vec<&str> = t.split(' ').collect();
    let Some(k) = (1..w.len()).rev().find(|k| matches!(w[*k].to_lowercase().as_str(), "what" | "whats" | "what's" | "find" | "calculate" | "how")) else { return };
    let mut facts = w[..k].join(" ").trim_end_matches([',', ';', '.', ':', ' ']).to_string();
    if !digit(&facts) {
        return;
    }
    let low = facts.to_lowercase();
    if let Some(s) = TELLS.iter().find(|s| low.starts_with(*s)) {
        facts = facts[s.len()..].to_string();
    }
    let much = w.get(k + 1).is_some_and(|x| matches!(x.to_lowercase().as_str(), "many" | "much"));
    let rest: Vec<&str> = w[k + 1 + much as usize..].iter().copied().filter(|x| !EMPTY.contains(&x.to_lowercase().as_str())).collect();
    let what = rest.join(" ");
    if rest.is_empty() || rest.len() > 3 || digit(&what) {
        return;
    }
    if much && unit::unit(&what).is_some() {
        // Things to fill have a volume; everything else is a length or a time that is there already
        for thing in ["box", "tank", "pool", "aquarium", "carton", "room", "suitcase"] {
            if let Some(r) = facts.to_lowercase().strip_prefix(thing) {
                add(format!("volume of a box {} in {what}", r.trim().replace(" x ", " by ")));
            }
        }
        add(format!("{facts} in {what}"));
    }
    ["$ of #", "# $", "$ where #", "$ with #"].iter().for_each(|p| add(p.replace('$', &what).replace('#', &facts)));
}

// ---------- a number that is told and not named ----------
/// "a number doubled plus 5" as 2*(x)+5.
fn formula(t: &str) -> Option<String> {
    let low = t.to_lowercase();
    let (before, after) = low.split_once("a number").or_else(|| low.split_once("a certain number"))?;
    let front = |b: &str| -> Option<[String; 2]> {
        let b = b.trim();
        let b = b.strip_prefix("when ").or(b.strip_prefix("if ")).unwrap_or(b).trim();
        let times = |n: &str, close: &str| Some([format!("{n}*("), close.to_string()]);
        Some(match b {
            "" | "the double of" | "the square of" => return if b.is_empty() { Some(["(".into(), ")".into()]) } else if b.contains("double") { times("2", ")") } else { Some(["(".into(), ")^2".into()]) },
            "twice" | "double" | "two times" => return times("2", ")"),
            "three times" | "triple" | "thrice" => return times("3", ")"),
            "four times" => return times("4", ")"),
            "five times" => return times("5", ")"),
            "half" | "half of" => return Some(["(".into(), ")/2".into()]),
            _ => {
                let w: Vec<&str> = b.split(' ').collect();
                match w[..] {
                    [n, "times"] if number(n) => [format!("{n}*("), ")".into()],
                    [n, "more", "than"] if number(n) => ["(".into(), format!(")+{n}")],
                    [n, "less", "than"] if number(n) => ["(".into(), format!(")-{n}")],
                    [.., "add", n, "to"] if number(n) => ["(".into(), format!(")+{n}")],
                    [.., "subtract" | "take", n, "from"] if number(n) => ["(".into(), format!(")-{n}")],
                    [.., "multiply"] => ["(".into(), ")".into()],
                    [.., "divide"] => ["(".into(), ")".into()],
                    _ => return None,
                }
            }
        })
    };
    let [a, b] = front(before)?;
    let mut out = format!("{a}x{b}");
    let w: Vec<&str> = after.split([' ', ',']).filter(|w| !w.is_empty() && !matches!(*w, "is" | "and" | "then")).collect();
    let mut k = 0;
    while k < w.len() {
        let n = |j: usize| w.get(k + j).copied().filter(|n| number(n));
        let (sign, m, step) = match w[k] {
            "doubled" => ("*", "2", 1),
            "tripled" => ("*", "3", 1),
            "halved" => ("/", "2", 1),
            "squared" => ("^", "2", 1),
            "plus" | "+" => ("+", n(1)?, 2),
            "minus" | "-" => ("-", n(1)?, 2),
            "times" => ("*", n(1)?, 2),
            "by" => (if before.contains("divide") { "/" } else { "*" }, n(1)?, 2),
            "increased" | "decreased" | "multiplied" | "divided" if w.get(k + 1) == Some(&"by") => (match w[k] { "increased" => "+", "decreased" => "-", "multiplied" => "*", _ => "/" }, n(2)?, 3),
            _ => return None,
        };
        out = format!("({out}){sign}{m}");
        k += step;
    }
    Some(out)
}
fn puzzle(t: &str, add: &mut dyn FnMut(String)) {
    let t = t.trim_end_matches(['?', '.']);
    for p in [
        "(the) (sum) (of) two numbers (add-up-to|add-to|sum-to|have-a-sum-of|is|sum-is) * (and|,) (they|have|their) differ-by|a-difference-of|difference-is|difference-of|difference *",
        "(find) two numbers with|whose (a) sum (of|is) * and (a) difference (of|is) *",
    ] {
        fits(t, p).into_iter().filter(|c| c.iter().all(|n| number(n))).for_each(|c| add(format!("solve x + y = {}, x - y = {}", c[0], c[1])));
    }
    if let Some(c) = fits(t, "(find) two numbers (that) (with|whose) (a) add-up-to|sum-of|sum-is|add-to * and (a) (whose) multiply-to|product-of|product-is *").into_iter().find(|c| c.iter().all(|n| number(n))) {
        add(format!("solve x + y = {}, x*y = {}", c[0], c[1]));
    }
    // A number doubled plus 5 is 17, what is the number
    let mut s = t.to_string();
    for end in [" what is the number", " what is it", " what was the number", " find the number", " what number is it", " what number"] {
        s = s.strip_suffix(end).unwrap_or(&s).trim_end_matches(',').to_string();
    }
    for sign in [" is equal to ", " you get ", " i get ", " equals ", " gives ", " makes ", " is ", " = "] {
        if let Some((l, r)) = s.rsplit_once(sign).filter(|(_, r)| number(r)) {
            formula(l.trim_end_matches([',', ' '])).into_iter().for_each(|f| add(format!("solve {f} = {r}")));
        }
    }
    // Tom is 3 times as old as Ann, together they are 48
    let times = |n: &str| match n { "twice" => Some("2".to_string()), "three times" => Some("3".into()), "four times" => Some("4".into()), _ => n.strip_suffix(" times").filter(|n| number(n)).map(str::to_string) };
    for c in fits(t, "* is * as old|heavy|tall|long|much|many|big as * (,) (and) together|in-total|the-sum-is (they) (are|have|weigh|is) *").into_iter().filter(|c| lone(c[0]) && lone(c[2]) && number(c[3])) {
        let first = |n: &str| n.chars().next().map(|c| c.to_ascii_lowercase()).filter(|c| c.is_ascii_lowercase() && !matches!(c, 'e' | 'i'));
        if let (Some(n), Some(a), Some(b)) = (times(c[1]), first(c[0]), first(c[2])) {
            let (a, b) = if a == b { ('x', 'y') } else { (a, b) };
            add(format!("solve {a} = {n}*{b}, {a} + {b} = {}", c[3]));
        }
    }
}

// ---------- sums in words ----------
fn sums(t: &str, add: &mut dyn FnMut(String)) {
    // 1250 a week in a year
    for c in fits(t, "(i) (earn|make|get|save|spend|pay) * a|an|per|every|each * (how) (much) (is) (that|it) (in|per|for|over|makes) a|an|one|per|each|every *") {
        let time = |u: &str| matches!(u, "hour" | "day" | "week" | "month" | "year");
        if let Some(n) = amount(c[0]).filter(|_| time(c[1]) && time(c[2])) {
            add(if c[1] == "hour" || c[2] == "hour" { format!("pay of {n} per {} as pay per {}", c[1], c[2]) } else { format!("{n} every {} for 1 {}", c[1], c[2]) });
        }
    }
    for c in fits(t, "(work) hours * at *").into_iter().chain(fits(t, "* hours at *")).filter(|c| number(c[0]) && amount(c[1]).is_some()) {
        add(format!("hourly wage of {} an hour for {} hours", c[1], c[0]));
    }
    // I have 50 and spend 12.75 and 8.40
    if let Some(v) = try_fit(t, &["i have|had * (and|,|but) (i) (have) (then) spend|spent|pay|paid|used|use|lost|lose|gave|give (away) * (,) (what|how) (much|many) (do|is|have|are) (i) (have) (left|remains|remaining|over) (over)"], |c| {
        let v: Option<Vec<String>> = std::iter::once(c[0]).chain(c[1].split([',', ';']).flat_map(|p| p.split(" and "))).map(|p| amount(p.trim())).collect();
        v.filter(|v| v.len() > 1 && has_word(t, &["left", "remains", "remaining", "over"]))
    }) {
        add(v.join(" - "));
    }
    // A bus holds 48, how many buses for 130 people
    let count = |t: &str| t.split(' ').next().filter(|n| number(n)).map(str::to_string);
    // Not "44 pieces and the baby needs 6 a day", nor "for 30 days": one number stands on each side, and the same things
    for c in fits(t, "(if) a|an|one|each|every * holds|carries|seats|takes|fits|has * (,) how many * (are) (do) (i|we) (needed|need) for *").into_iter().filter(|c| c[1].split(' ').count() < 4 && [c[1], c[3]].iter().all(|x| x.split(' ').filter(|w| w.contains(|c: char| c.is_ascii_digit())).count() == 1) && !has_word(c[3], &["day", "days", "week", "weeks", "month", "months", "year", "years", "hour", "hours"])) {
        if let (Some(a), Some(b)) = (count(c[1]), count(c[3])) {
            add(format!("Ceiling[{b}/{a}]"));
        }
    }
    // How many bottles of 0.75 l from 30 l
    let big = |t: &str| t.trim_end_matches('?').split(' ').map(|w| if w == "l" { "L".to_string() } else { w.strip_suffix('l').filter(|n| number(n)).map_or(w.to_string(), |n| format!("{n} L")) }).collect::<Vec<_>>().join(" ");
    for c in fits(t, "how many * of * from|out-of|in|fit-in|can-i-fill-from|can-i-fill-with|can-be-filled-from|do-i-get-from *").into_iter().filter(|c| lone(c[0]) && digit(c[1]) && digit(c[2]) && [c[1], c[2]].iter().all(|m| quod_engine::units::calculate(&big(m)).is_some_and(|r| r.is_ok()))) {
        add(format!("({}) / ({})", big(c[2]), big(c[1])));
    }
    for c in fits(t, "(what) (is) (the) (age) difference (in) (age) between * and *").into_iter().filter(|c| c.iter().all(|y| y.len() == 4 && number(y)) && has_word(t, &["age"])) {
        add(if c[0] < c[1] { format!("{} - {}", c[1], c[0]) } else { format!("{} - {}", c[0], c[1]) });
    }
    // Multiply 12 by 15 and add 7
    for c in fits(t, "multiply * by * (and|,) (then) add|plus *").into_iter().filter(|c| c.iter().all(|n| number(n))) {
        add(format!("{} * {} + {}", c[0], c[1], c[2]));
    }
    for c in fits(t, "multiply * by * (and|,) (then) subtract|minus *").into_iter().filter(|c| c.iter().all(|n| number(n))) {
        add(format!("{} * {} - {}", c[0], c[1], c[2]));
    }
    for c in fits(t, "(the) sum|total (of) (all) (the) (whole) numbers|integers (from) * to *") {
        add(format!("sum of {} to {}", c[0], c[1]));
    }
    // A shirt was 80, now 60
    for c in fits(t, "* was|were|cost * (,) (and|but) (is|it) (is|costs) now * (,) (how|what) (much|many) (is) (the|that) (percent|percentage|discount|%) (off|is|less|discount|cheaper|more|change|increase) (that)").into_iter().filter(|c| amount(c[1]).is_some() && amount(c[2]).is_some() && has_word(t, &["percent", "percentage", "discount"])) {
        add(format!("percent change from {} to {}", amount(c[1]).unwrap_or_default(), amount(c[2]).unwrap_or_default()));
    }
    for c in fits(t, "* instead-of * (,) (how|what) (many|much) (percent|percentage) (off|less|more|is|change|cheaper) (that|is) (it)").into_iter().filter(|c| c.iter().all(|n| number(n)) && has_word(t, &["percent", "percentage"])) {
        add(format!("percent change from {} to {}", c[1], c[0]));
    }
    for c in fits(t, "(if) (i) pay|paid * instead-of * (,) how much (do|did|have|will) (i) save|saved") {
        if let (Some(a), Some(b)) = (amount(c[0]), amount(c[1])) {
            add(format!("{b} - {a}"));
        }
    }
    // Jacket 120 minus 30% then another 10% off
    for c in fits(t, "* minus|less|with * (off) (and|,) then (another|a|further) (further) * off|less|discount").into_iter().filter(|c| c[1].ends_with('%') && c[2].ends_with('%')) {
        if let Some(n) = c[0].rsplit(' ').next().and_then(amount) {
            add(format!("{n} with {} off then {} off", c[1], c[2]));
        }
    }
    for c in fits(t, "(what) (is) (the) price before (the) * vat|tax (if) (it|the) (price|total) (is) * with|including (the) (vat|tax)").into_iter().filter(|c| c[0].ends_with('%')) {
        amount(c[1]).into_iter().for_each(|n| add(format!("{n} including {} tax", c[0])));
    }
    // My car uses 7 litres per 100 km and gas is 1.80, how much for 450 km
    for c in fits(t, "(if) (my|a|the) car uses|needs|takes|drinks * litres|liters|l per 100 km (,) (and) (the) gas|petrol|fuel|diesel (costs|is|at) * (per) (litre|liter) (,) (what|how) (much) (does|is|do) (it|i) (cost|pay) for * km") {
        if number(c[0]) && number(c[2]) {
            amount(c[1]).into_iter().for_each(|p| add(format!("fuel cost for {} km at {} l per 100 km at {p} per litre", c[2], c[0])));
        }
    }
    for c in fits(t, "(what) (is) (the) (my) arrival (time) (if|when) (i) (leaving|leave|departing|depart|starting|start) (at) * (,) (and) (driving|drive|travelling|traveling|going) * at *") {
        if let Some(m) = minutes(c[1], c[2]).filter(|_| c[0].contains(':')) {
            add(format!("{} plus {m}", c[0]));
        }
    }
    // Shapes with the names of everyday things
    for c in fits(t, "how big|large is a pizza (with|of) (a) (diameter) (of) * (diameter|wide|across)").into_iter().filter(|c| digit(c[0])) {
        add(format!("area of a circle with diameter {}", c[0]));
    }
    for c in fits(t, "* cylinder|can|tin * wide|across|in-diameter|diameter (and) * high|tall|long|deep|height").into_iter().filter(|c| digit(c[1]) && digit(c[2])) {
        add(format!("{} cylinder with diameter {} and height {}", c[0], c[1], c[2]));
    }
    for c in fits(t, "how much water (fits|is|goes) (in|into) (a|an|the|my) * (that) (is) * by * by * (deep)").into_iter().filter(|c| c[1..].iter().all(|x| digit(x))) {
        add(format!("volume of a box {} by {} by {} in litres", c[1], c[2], c[3]));
    }
    for c in fits(t, "(a) ladder * long (,) (its|the|with) (its) foot|base|bottom (is) * (away) from the|a wall (,) (how) (high|far) (does|will|can) (it) (reach|go) (up)") {
        add(format!("other leg of a right triangle with leg {} and hypotenuse {}", c[1], c[0]));
    }
    for c in fits(t, "(the) (probability|chance|chances|odds) (of|to) (getting|get|toss|throw) * heads|tails (out) of|in *").into_iter().filter(|c| number(c[0]) && c[1].split(' ').next().is_some_and(number)) {
        let side = if has_word(t, &["heads"]) { "heads" } else { "tails" };
        add(format!("probability of {} {side} in {} flips", c[0], c[1].split(' ').next().unwrap_or_default()));
    }
    for c in fits(t, "(pick|choose|select) (a|one) random name|person|winner|item|one from|out-of|of *").into_iter().chain(fits(t, "pick|choose|select a|one random name|person|winner|item|one from *")) {
        let v: Vec<&str> = c[0].split([',', ';']).flat_map(|p| p.split(" and ")).flat_map(|p| p.split(" or ")).flat_map(|p| p.split(' ')).filter(|p| !p.is_empty() && !matches!(*p, "and" | "or")).collect();
        add(format!("pick one from {}", v.join(", ")));
    }
    for c in fits(t, "energy of a|an (moving) car|train|bike|body|ball|object at * with (a) mass (of) *").into_iter().filter(|c| digit(c[0]) && digit(c[1])) {
        add(format!("kinetic energy of {} at {}", c[1], c[0]));
    }
    for c in fits(t, "* in metric (units)").into_iter().filter(|c| digit(c[0]) && !c[0].contains(" and ")) {
        add(format!("{} in cm", c[0]));
        add(format!("{} in kg", c[0]));
    }
    for c in fits(t, "(how) (do|to|can) (i|you) get|go|change|convert (from) * (in) to|into *").into_iter().filter(|c| c.iter().all(|u| unit::unit(u).is_some())) {
        add(format!("1 {} in {}", c[0], c[1]));
    }
    for c in fits(t, "palindrome (check|test) (of|for) *") {
        add(format!("is {} a palindrome", c[0]));
    }
    // The spaces of "dirty room" do not count
    for c in fits(t, "is * (an) anagram of *").into_iter().filter(|c| c.iter().any(|w| w.contains(' '))) {
        add(format!("is {} an anagram of {}", c[0].replace(' ', ""), c[1].replace(' ', "")));
    }
    // Gandhi's birthday
    for (k, s) in t.match_indices("'s ").chain(t.match_indices("\u{2019}s ")).take(1) {
        let (who, what) = (t[..k].trim_start_matches("what is "), &t[k + s.len()..]);
        if !who.is_empty() && what.split(' ').count() < 4 && !digit(what) {
            add(format!("{what} of {who}"));
        }
    }
    // An average of 80 is wanted, and all tests but one are done
    for c in fits(t, "(if) i need|want (an|a) average (of) * (and|,) (i) have|got * (,) what (score|mark|grade) (do) (i) (must) need|get (i) (to) (get) (on|in) (the|my) (next|last|final|second|third|fourth|fifth|sixth) (test|exam|one)").into_iter().filter(|c| number(c[0])) {
        let v: Vec<&str> = c[1].split([',', ' ']).filter(|n| !n.is_empty() && *n != "and").collect();
        if v.len() > 1 && v.iter().all(|n| number(n)) {
            add(format!("solve ({} + x)/{} = {}", v.join(" + "), v.len() + 1, c[0]));
        }
    }
    for c in fits(t, "(what) (is) (the) mass|weight (of|does) * m^3|m3|cubic-metres|cubic-meters|cubic-metre|cubic-meter (of) water").into_iter().chain(fits(t, "how much|heavy (does|do|is|are) * m^3|m3|cubic-metres|cubic-meters|cubic-metre|cubic-meter (of) water (weigh|have)")).filter(|c| number(c[0])) {
        add(format!("({} m^3) * (1000 kg/m^3)", c[0]));
    }
    valued(t).into_iter().for_each(&mut *add);
    // 2 pizzas 26 cm or 1 pizza 36 cm
    if has_word(t, &["pizza", "pizzas"]) {
        let v: Vec<(f64, f64)> = t.split(" or ").flat_map(|p| p.split(" than ")).filter_map(|p| {
            let n: Vec<f64> = p.split(' ').filter_map(|w| match w { "a" | "one" => Some(1.0), "two" => Some(2.0), "three" => Some(3.0), _ => w.trim_end_matches(|c: char| c.is_alphabetic() || c == '?' || c == ',').parse().ok() }).collect();
            if let [a, d] = n[..] { Some((a, d)) } else { None }
        }).collect();
        if let [(a, d), (b, e)] = v[..] {
            add(format!("which is bigger {a}*{d}^2 or {b}*{e}^2"));
        }
    }
}
/// F = ma, m = 5 kg, a = 2 m/s^2: a product of letters with measures for each of them.
fn valued(t: &str) -> Option<String> {
    let t = t.replace('=', " = ").replace([',', ';'], " ");
    let w: Vec<&str> = t.split_whitespace().filter(|w| !matches!(*w, "with" | "where" | "when" | "if" | "and" | "for" | "given")).collect();
    let at: Vec<usize> = (0..w.len().saturating_sub(1)).filter(|k| w[k + 1] == "=" && w[*k].len() == 1).collect();
    let (first, rest) = at.split_first().filter(|a| *a.0 == 0 && !a.1.is_empty())?;
    let value = |k: usize| { let to = at.iter().copied().find(|n| *n > k).unwrap_or(w.len()); w[k + 2..to].join(" ") };
    let known: Vec<(&str, String)> = rest.iter().map(|k| (w[*k], value(*k))).collect();
    if !known.iter().any(|v| v.1.contains(char::is_alphabetic)) || !known.iter().all(|v| v.1.starts_with(|c: char| c.is_ascii_digit())) {
        return None;
    }
    let mut out = String::new();
    for c in value(*first).chars().filter(|c| *c != ' ') {
        if c.is_alphabetic() {
            let v = &known.iter().find(|v| v.0.starts_with(c))?.1;
            out += if out.ends_with(')') { " * " } else { "" };
            out += &format!("({v})");
        } else if matches!(c, '*' | '/') {
            out += &format!(" {c} ");
        } else {
            return None;
        }
    }
    Some(out)
}
/// The time for a way in whole minutes: 210 km at 70 km/h is 180 minutes.
fn minutes(way: &str, speed: &str) -> Option<String> {
    let r = quod_engine::units::calculate(&format!("({way}) / ({speed}) in min"))?.ok()?;
    let m = Some(r.value).filter(|m| m.is_int())?;
    Some(format!("{m} minutes"))
}

/// The question in plain words, the likeliest first. Each still has to fit a reader word for word.
pub fn others(t: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    let mut add = |q: String| if q != t && !out.contains(&q) && out.len() < 40 { out.push(q) };
    let low = t.to_lowercase();
    let t = t.trim_end_matches(['?', '.', ' ', '!']);
    sums(&low.trim_end_matches(['?', '.', ' ', '!']).replace("a dozen", "12"), &mut add);
    puzzle(&low, &mut add);
    compared(t, &mut add);
    told(t, &mut add);
    jotted(t, &mut add);
    if low.contains("dozen") {
        add(low.replace("two dozen", "24").replace("half a dozen", "6").replace("a dozen", "12"));
    }
    out
}

// ---------- readings that leave something out ----------
/// Texts that a reader would answer without a part of them, or with another meaning.
pub fn turned(t: &str) -> Option<String> {
    checked(t).or_else(|| plainly(t)).or_else(|| signs(t))
}
/// "md5 of the empty string": of no letters, and not of these words.
pub fn empty(t: &str) -> Option<String> {
    let c = fits(t, "(what) (is) (the) * (hash) (of|for) (the|an) empty string|text").first().or(fits(t, "(what) (is) (the) * (hash) of|for \"\"").first())?[0].to_uppercase();
    let how = match c.trim_end_matches(" HASH").trim_end_matches(" OF") { "MD5" => "MD5", "SHA1" | "SHA-1" | "SHA 1" => "SHA", "SHA256" | "SHA-256" | "SHA 256" => "SHA256", "SHA512" | "SHA-512" | "SHA 512" => "SHA512", _ => return None };
    Some(format!("Hash[\"\", \"{how}\", \"HexString\"]"))
}
/// Signs and short forms that mean something else in a formula.
fn signs(t: &str) -> Option<String> {
    // Two resistors side by side, and not "or"
    if let Some((a, b)) = t.split_once(" || ") {
        let ohm = |x: &str| {
            let n = x.trim().trim_end_matches("ohms").trim_end_matches("ohm").trim_end_matches('\u{3a9}').trim();
            let (n, u) = n.strip_suffix(['k', 'K']).map_or((n, "ohm"), |n| (n.trim(), "kohm"));
            (number(n) && n != x.trim()).then(|| format!("{n} {u}"))
        };
        return Some(format!("{} and {} in parallel", ohm(a)?, ohm(b)?));
    }
    // K6 is a graph and no letter that takes values
    if let Some(n) = fits(t, "draw|plot|show|picture (me) (of) (the) (complete) (graph) *").into_iter().find_map(|c| c[0].strip_prefix('K').filter(|n| (1..100).contains(&n.parse::<u32>().unwrap_or(0)))) {
        return Some(format!("draw complete graph with {n} vertices"));
    }
    // "52 N 13 E" and "52.5163, 13.3777" are places on a map, and N and E no letters
    let w: Vec<&str> = t.split([' ', ',', '\u{b0}']).filter(|w| !w.is_empty()).collect();
    match w[..] {
        [a, s @ ("+" | "-" | "*"), b, "hex"] if [a, b].iter().all(|x| x.chars().all(|c| c.is_ascii_hexdigit())) => return Some(format!("0x{a} {s} 0x{b} in hex")),
        [a, n @ ("N" | "S"), b, e @ ("E" | "W")] if number(a) && number(b) => return Some(format!("map of {}{a}, {}{b}", if n == "S" { "-" } else { "" }, if e == "W" { "-" } else { "" })),
        [a, b] if t.contains(", ") && [a, b].iter().all(|x| number(x.trim_start_matches('-')) && x.split_once('.').is_some_and(|d| d.0 != "0" && d.1.len() > 3)) => return Some(format!("map of {a}, {b}")),
        _ => {}
    }
    // A number that the bits have no room for, and one that they have
    if let Some(c) = fits(t, "(how) (is) * (stored) (written) in|as|with (an|a) (unsigned) * bit|bits (number|integer|binary)").into_iter().find(|c| c.iter().all(|x| digit(x))) {
        let (n, bits) = (c[0].parse::<u128>().ok()?, c[1].parse::<u32>().ok().filter(|b| (1..=64).contains(b))?);
        return Some(if n >> bits == 0 { format!("{n} in binary") } else { format!("{n} in two's complement with {bits} bits") });
    }
    // Lists of letters have no holiday in them
    if let Some(c) = fits(t, "next letter|letters|number|item|term (in) (:) *").into_iter().find(|c| c[0].split([',', ' ']).all(|x| x.chars().count() < 2 && !digit(x))) {
        return Some(format!("what comes next in {}", c[0]));
    }
    None
}
/// Units and letters as they are jotted down: "60w 8h 30 days kwh", "R=10 I=2 V=?", "13 bin".
fn jotted(t: &str, add: &mut dyn FnMut(String)) {
    let low = t.to_lowercase();
    let w: Vec<&str> = low.split(' ').filter(|w| !w.is_empty()).collect();
    let of = |x: &str, u: &str| x.strip_suffix(u).filter(|n| number(n)).map(str::to_string);
    match w[..] {
        [p, h, d, "days" | "day" | "d", ..] if number(d) => {
            if let (Some(p), Some(h)) = (of(p, "w"), of(h, "h")) {
                add(format!("{p} W * {h} h * {d} in kWh"));
            }
        }
        [e, "wh", v, "ah"] if number(e) => _ = of(v, "v").map(|v| add(format!("{e} Wh / {v} V in Ah"))),
        [n, "bin"] if digit(n) && n.contains(|c| c > '1') => add(format!("{n} in binary")),
        ["scale", a, "=", b] => {
            let apart = |x: &str| x.find(|c: char| c.is_alphabetic()).filter(|k| number(&x[..*k])).map(|k| format!("{} {}", &x[..k], &x[k..]));
            if let (Some(a), Some(b)) = (apart(a), apart(b)) {
                add(format!("{b} / {a}"));
            }
        }
        [a, "<<", b] if digit(a) && digit(b) => add(format!("shift {a} left by {b}")),
        [a, ">>", b] if digit(a) && digit(b) => add(format!("shift {a} right by {b}")),
        _ => {}
    }
    // Two of volts, amperes, ohms and watts are known, and one is asked for
    let parts: Vec<(&str, &str)> = w.iter().filter_map(|x| x.trim_end_matches(',').split_once('=')).collect();
    if let [a, b, c] = parts[..] {
        let known: Vec<String> = [a, b, c].iter().filter(|x| number(x.1)).filter_map(|x| Some(format!("{} {}", x.1, match x.0 { "r" => "ohm", "i" => "A", "u" | "v" => "V", "p" => "W", _ => return None }))).collect();
        let want = [a, b, c].iter().find(|x| matches!(x.1, "?" | "")).and_then(|x| Some(match x.0 { "r" => "resistance", "i" => "current", "u" | "v" => "voltage", "p" => "power", _ => return None }));
        if let (3, [x, y], Some(want)) = (w.len(), &known[..], want) {
            add(format!("{want} for {x} and {y}"));
        }
    }
    // "1:25000 7cm": a scale and a length on the map
    if let [s, n] = w[..] {
        if s.strip_prefix("1:").is_some_and(digit) && n.starts_with(|c: char| c.is_ascii_digit()) && !n.contains(':') {
            add(format!("scale {s} map distance {n} real distance"));
        }
    }
    // "paris to london": two names and nothing else
    if let Some((a, b)) = t.split_once(" to ").filter(|(a, b)| [a, b].iter().all(|x| x.len() > 2 && x.split(' ').count() < 4 && !x.contains(|c: char| !c.is_alphabetic() && c != ' '))) {
        add(format!("distance from {a} to {b}"));
    }
}
/// "check my work: 2x + 3 = 11, 2x = 8, x = 4" and "did I simplify 12/18 = 2/3 correctly": working, one step on a line.
fn checked(t: &str) -> Option<String> {
    const OWN: &[&str] = &[
        "(please|can-you|could-you) (please) check|verify|correct my|this|the|our (own) work|working|answer|answers|solution|homework|steps|step|calculation|calculations|result|algebra|maths|math|factorisation|factorization|simplification|derivative|integral|equation (:) (of|for) *",
        "(did|have) i simplify|simplified|solve|solved|calculate|calculated|work-out|factor|factored|expand|expanded|do|done (this|it) correctly|right (:) *",
        "(did|have) i simplify|simplified|solve|solved|calculate|calculated|work-out|factor|factored|expand|expanded|do|done * correctly|right",
        "is this|my (work|working|answer|solution) right|correct (:) *",
    ];
    let rest = OWN.iter().find_map(|p| fits(t, p).first().map(|c| c[0].trim_start_matches([':', ' '])))?;
    let steps: Vec<&str> = rest.split(", ").map(str::trim).collect();
    let lines = if steps.len() > 1 && steps.iter().all(|s| s.contains('=')) {
        steps.join("\n")
    } else {
        let (a, b) = rest.split_once(" is ").or_else(|| rest.split_once('=')).filter(|(_, b)| !b.contains('='))?;
        // What has a value is compared, and what has letters in it is worked through
        let plain = a.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '(' | '-')) && !a.replace(" of ", "").contains(char::is_alphabetic);
        if plain { format!("is {} = {}", a.trim(), b.trim()) } else { format!("{}\n= {}", a.trim(), b.trim()) }
    };
    Some(lines)
}
fn plainly(t: &str) -> Option<String> {
    // "30 l / 0.75 l": what stands behind both numbers with a space is the litre or the tonne, and no letter of a formula
    if let [a, u, "/", b, v] = t.split(' ').collect::<Vec<_>>()[..] {
        if let (true, Some(w)) = (u == v && number(a) && number(b), match u { "l" => Some("litres"), "t" => Some("tonnes"), _ => None }) {
            return Some(format!("{a} {w} / {b} {w}"));
        }
    }
    if !fits(t, "how (do|to|can|does|would|should) (i|you|we|one) calculate|find|get|work-out|compute|figure-out|do (a|the) percentage|percentages|percent").is_empty() {
        return Some("how to find percentage".into());
    }
    let low = t.to_lowercase();
    if let Some(c) = fits(t, "is * (already) (fully|completely) simplified|reduced").first().or(fits(t, "is * (already) in (its|the) simplest|lowest form|terms").first()) {
        return Some(format!("simplify {}", c[0]));
    }
    // Without numbers it is a question for the rule
    if let Some(r) = rule(&low).filter(|_| low.starts_with("what")) {
        return Some(format!("how to find {}", r.0.split('|').next()?));
    }
    if matches!(low.as_str(), "how do i convert fahrenheit to celsius" | "how to convert fahrenheit to celsius" | "convert fahrenheit to celsius" | "how do you convert fahrenheit to celsius" | "fahrenheit to celsius formula" | "formula for fahrenheit to celsius") {
        return Some("how to find fahrenheit in celsius".into());
    }
    if matches!(low.as_str(), "how do i convert celsius to fahrenheit" | "how to convert celsius to fahrenheit" | "convert celsius to fahrenheit" | "how do you convert celsius to fahrenheit" | "celsius to fahrenheit formula" | "formula for celsius to fahrenheit") {
        return Some("how to find celsius in fahrenheit".into());
    }
    // "square of 5 minus 3" is 5^2 - 3 and no "5 minus 3 squared": a number and at most its unit
    if let Some(c) = fits(&low, "(what) (is) (the) square of *").into_iter().find(|c| number(c[0]) && c[0].split(' ').count() < 3) {
        return Some(format!("{} squared", c[0]));
    }
    if let Some(c) = fits(&low, "(what) (is) (the) cube of *").into_iter().find(|c| number(c[0]) && c[0].split(' ').count() < 3) {
        return Some(format!("{} cubed", c[0]));
    }
    if let Some(c) = fits(&low, "days from|between * to|and today").first() {
        return Some(format!("how many days from {} to today", c[0]));
    }
    // A tip that is not named is no reason to forget the people
    if let Some(c) = fits(&low, "(a) (what) (is) (the) tip for|on * (dollars|euros|bucks) (,) (split|shared|divided) (between|by|among|for) * ways|people|persons|friends").into_iter().find(|c| amount(c[0]).is_some() && number(c[1])) {
        return Some(format!("15% tip on {} for {} people", amount(c[0])?, c[1]));
    }
    if let Some(c) = fits(&low, "pick|choose|select a|one random name|person|winner|item|one from *").first() {
        let v: Vec<&str> = c[0].split([',', ';']).flat_map(|p| p.split(" and ")).flat_map(|p| p.split(' ')).filter(|p| !p.is_empty()).collect();
        return (v.len() > 1).then(|| format!("pick one from {}", v.join(", ")));
    }
    None
}

// ---------- how do I ... ----------
/// Names, the rule in words, the formula, and a question with numbers.
type Rule = (&'static str, &'static str, &'static str, &'static str);
const RULES: &[Rule] = &[
    ("a percentage|percentage|percentages|percent|a percent|the percentage", "Divide the part by the whole and multiply by 100", "percentage = part / whole × 100", "what percent is 45 of 60"),
    ("percent change|percentage change|the percentage change|a percentage increase|percentage increase|percent increase|percent decrease|percentage decrease|a percent increase", "Divide the difference by the old value and multiply by 100", "change = (new - old) / old × 100", "percent change from 80 to 92"),
    ("a discount|discount|the discount|percent off|a sale price", "Multiply the price by 1 minus the discount", "new price = price × (1 - percent / 100)", "25% off 80"),
    ("vat|the vat|sales tax|tax|gst|value added tax", "Multiply the price without tax by the rate; to take tax out of a price, divide by 1 plus the rate", "with tax = price × (1 + rate / 100)", "100 plus 19% tax"),
    ("a tip|tip|the tip|tips", "Multiply the bill by the percentage and divide by 100", "tip = bill × percent / 100", "20% tip on 45.50"),
    ("compound interest|the compound interest", "Interest is added every year and earns interest itself", "in the end = start × (1 + rate / 100)^years", "compound interest on 1000 at 5% for 10 years"),
    ("simple interest|interest", "The same interest every year, on what was there at the start", "interest = start × rate / 100 × years", "simple interest on 1000 at 5% for 3 years"),
    ("standard deviation|the standard deviation", "How far values lie from their mean: the square root of the mean of the squared distances. For a sample one divides by n - 1 and not by n", "s = √(Σ (x - mean)² / (n - 1))", "standard deviation of 2, 4, 4, 6"),
    ("the variance|variance", "The mean of the squared distances from the mean. For a sample one divides by n - 1 and not by n", "s² = Σ (x - mean)² / (n - 1)", "variance of 2, 4, 4, 6"),
    ("the mean|mean|the average|an average|average|averages", "Add all values and divide by how many there are", "mean = sum / number of values", "mean of 2, 4, 9"),
    ("the median|median", "Sort the values and take the one in the middle; of two in the middle, take their mean", "the middle value", "median of 3, 1, 4, 1, 5"),
    ("the mode|mode", "The value that occurs most often", "the most frequent value", "mode of 3, 1, 4, 1, 5"),
    ("the slope|slope|the slope between two points|slope between two points|the slope of a line|the gradient of a line|the slope from two points", "Divide the difference in height by the difference in width", "m = (y₂ - y₁) / (x₂ - x₁)", "slope of the line through (1,2) and (3,8)"),
    ("the sum of two fractions|fractions|add fractions|to add fractions|subtract fractions|adding fractions", "Bring both to the same denominator, then add the numerators", "a/b + c/d = (a d + b c) / (b d)", "3/4 + 5/6"),
    ("the product of two fractions|multiply fractions|multiplying fractions", "Multiply the numerators and multiply the denominators", "a/b × c/d = (a c) / (b d)", "3/4 * 5/6"),
    ("the quotient of two fractions|divide fractions|dividing fractions", "Turn the second fraction upside down and multiply", "a/b ÷ c/d = (a d) / (b c)", "3/4 / (5/6)"),
    ("speed|the speed|average speed", "Divide the distance by the time", "speed = distance / time", "240 km in 3 hours"),
    ("density|the density", "Divide the mass by the volume", "density = mass / volume", "density of gold"),
    ("fahrenheit in celsius", "Take away 32, then multiply by 5/9", "°C = (°F - 32) × 5/9", "72 fahrenheit in celsius"),
    ("celsius in fahrenheit", "Multiply by 9/5, then add 32", "°F = °C × 9/5 + 32", "20 celsius in fahrenheit"),
    ("probability|a probability|the probability", "Divide the number of cases that you want by the number of all cases, if all are equally likely", "p = wanted cases / all cases", "probability of rolling a sum of 7 with 2 dice"),
    ("profit margin|the profit margin|margin|a margin", "Divide the profit by the selling price", "margin = (price - cost) / price × 100", "margin if cost is 60 and price is 80"),
];
fn rule(t: &str) -> Option<&'static Rule> {
    let t = t.trim().trim_end_matches(['?', '.', ' ', '!']);
    let mut what = None;
    for p in [
        "(please) (tell|show) (me) how do|can|does|would|to (i|you|we|one) (to) calculate|find|work-out|figure-out|compute|get|determine|do|convert|add|subtract|multiply|divide *",
        "(the) formula for|of (the) *",
        "what is (the) (formula) (for) (the) *",
        "(what) (is) (the) * formula",
    ] {
        for c in fits(t, p) {
            let c = c[0];
            // "how to add fractions" loses its verb in the pattern
            let verb = ["subtract", "multiply", "divide"].iter().find(|v| c == "fractions" && has_word(t, &[v])).map(|v| format!("{v} fractions"));
            let c = verb.as_deref().unwrap_or(c);
            what = what.or_else(|| RULES.iter().find(|r| r.0.split('|').any(|n| n == c)));
        }
    }
    // "what is speed" and "what is a percent" ask for a word, which the dictionary explains
    what.filter(|r| !t.starts_with("what is ") || t.contains("formula") || r.0.contains("standard deviation") || r.0.contains("variance") || matches!(t, "what is the mean" | "what is the median" | "what is the mode" | "what is the average"))
}
/// How to work something out, where no numbers are given.
pub fn read(t: &str) -> Reply {
    if matches!(t.to_lowercase().trim_end_matches(['?', '!', ' ']), "help" | "what can you do" | "what can i ask" | "what can i ask you" | "who are you" | "what are you" | "what is this" | "what is quod" | "how does this work" | "examples") {
        let lines = ["calculations and formulas, with the steps", "units, money, dates and times", "statistics and chance", "facts about countries, people, planets, elements and foods", "pictures of functions and figures"].map(Piece::from).to_vec();
        return Some(Ok(Found::new("Quod", "what can be asked").answer("What can be asked", lines, Grade::NO_CLAIM, "").ask_next(["15% of 80", "solve 2x + 3 = 7", "5 feet 7 inches in cm", "population of France", "plot x^2"])));
    }
    let r = rule(&t.to_lowercase())?;
    let name = r.0.split('|').next()?;
    Some(Ok(Found::new("Rules", format!("how to find {name}")).answer("How it is done", vec![Piece::from(r.2)], Grade::SOURCED, "This is the usual rule").note(format!("{}.", r.1)).note("Put your own numbers in, as in the question below.").ask_next([r.3])))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plain_questions() {
        for (a, b) in [
            ("12 V and 4 ohm, what current", "current of 12 V and 4 ohm"), ("nile vs amazon length", "length of nile and amazon"), ("is the nile longer than the amazon", "length of the nile and the amazon"), ("mount everest or k2 which is higher", "height of mount everest and k2"),
            ("which is closer to the sun venus or mars", "distance from the sun of venus and mars"), ("tokyo or delhi which has more people", "population of tokyo and delhi"), ("whats bigger 0.75 or 2/3", "which is bigger 0.75 or 2/3"),
            ("12 oz for $3 or 1 lb for $3.80", "which is cheaper 12 oz for $3 or 1 lb for $3.80"), ("6 eggs for 2.10 or 10 for 3.20", "which is cheaper 6 eggs for 2.10 or 10 eggs for 3.20"),
            ("1250 a week in a year", "1250 every week for 1 year"), ("15 an hour per year", "pay of 15 per hour as pay per year"), ("hours 37.5 at 18.50", "hourly wage of 18.50 an hour for 37.5 hours"), ("i have 50 and spend 12.75 and 8.40 what is left", "50 - 12.75 - 8.40"),
            ("a bus holds 48 how many buses for 130 people", "Ceiling[130/48]"), ("how many bottles of 0.75 l from 30 l", "(30 L) / (0.75 L)"), ("age difference between 1985 and 1992", "1992 - 1985"), ("arrival time leaving 9:15 driving 210 km at 70 km/h", "9:15 plus 180 minutes"),
            ("two numbers add up to 20 and differ by 4", "solve x + y = 20, x - y = 4"), ("the sum of two numbers is 30 and their difference is 6", "solve x + y = 30, x - y = 6"), ("a number doubled plus 5 is 17", "solve (((x))*2)+5 = 17"), ("three times a number minus 4 is 20", "solve (3*(x))-4 = 20"),
            ("if you add 7 to a number you get 15 what is the number", "solve (x)+7 = 15"), ("tom is 3 times as old as ann, together they are 48", "solve t = 3*a, t + a = 48"), ("im 5 foot 7 how many cm is that", "5 foot 7 in cm"), ("box 30 x 40 x 50 cm how many litres", "volume of a box 30 by 40 by 50 cm in litres"),
            ("if i pay 45 instead of 60 how much do i save", "60 - 45"), ("60 instead of 80 how many percent", "percent change from 80 to 60"), ("jacket 120 minus 30% then another 10% off", "120 with 30% off then 10% off"), ("2 pizzas 26 cm or 1 pizza 36 cm", "which is bigger 2*26^2 or 1*36^2"),
            ("is a 40 cm pizza bigger than two 28 cm pizzas", "which is bigger 1*40^2 or 2*28^2"), ("chance to get 3 heads out of 5", "probability of 3 heads in 5 flips"), ("multiply 12 by 15 and add 7", "12 * 15 + 7"),
            ("f = ma m = 5 kg a = 2 m/s^2", "(5 kg) * (2 m/s^2)"), ("mass of 2 m^3 of water", "(2 m^3) * (1000 kg/m^3)"), ("gandhi's birthday", "birthday of gandhi"), ("how to get from kg to pounds", "1 kg in pounds"), ("i need an average of 80 and have 75 82 78 what do i need on the fourth test", "solve (75 + 82 + 78 + x)/4 = 80"),
            ("i had 200 euros and spent 45.50 how much is left", "200 - 45.50"),
            ("60w 8h 30 days kwh", "60 W * 8 h * 30 in kWh"), ("100 wh 12v ah", "100 Wh / 12 V in Ah"), ("R=10 I=2 V=?", "voltage for 10 ohm and 2 A"), ("13 bin", "13 in binary"), ("1 << 10", "shift 1 left by 10"), ("paris to london", "distance from paris to london"),
        ] {
            assert!(others(a).contains(&b.to_string()), "{a}: {:?}", others(a));
        }
        for (a, b) in [("check my work: 2x + 3 = 11, 2x = 8, x = 4", "2x + 3 = 11\n2x = 8\nx = 4"), ("check my answer: derivative of x^3 is 3x^2", "derivative of x^3\n= 3x^2"), ("did I simplify correctly 12/18 = 2/3", "is 12/18 = 2/3"), ("is 2/4 fully simplified", "simplify 2/4"), ("30 l / 0.75 l", "30 litres / 0.75 litres"),
            ("10k || 10k", "10 kohm and 10 kohm in parallel"), ("ff + 1 hex", "0xff + 0x1 in hex"), ("52 N 13 E", "map of 52, 13"), ("33.8567 S 151.2152 E", "map of -33.8567, 151.2152"), ("52.5163, 13.3777", "map of 52.5163, 13.3777"), ("draw K6", "draw complete graph with 6 vertices"),
            ("300 in 8 bit", "300 in two's complement with 8 bits"), ("200 in 8 bit", "200 in binary"), ("next number in a, b, c", "what comes next in a, b, c"), ("how do i calculate a percentage", "how to find percentage"), ("the square of 13", "13 squared"), ("cube of 4", "4 cubed"), ("days from 1 jan 2026 to today", "how many days from 1 jan 2026 to today"), ("tip for 80 dollars split 4 ways", "15% tip on 80 for 4 people"), ("what is standard deviation", "how to find standard deviation"), ("pick a random name from ann bob and carl", "pick one from ann, bob, carl")] {
            assert_eq!(turned(a).as_deref(), Some(b), "{a}");
        }
        for a in ["what is the mean of 2, 4, 9", "what is speed", "the square of x", "derivative of x^2", "what is a mean", "p || q", "t test 5, 6, 9 against 7", "draw K", "next number in 2, 4, 6"] {
            assert_eq!(turned(a), None, "{a}");
        }
    }
    #[test]
    fn rules_in_words() {
        for q in ["how do i calculate a percentage", "how to calculate vat", "how do you calculate compound interest", "how to find the slope between two points", "how to add fractions", "what is the formula for compound interest"] {
            assert!(read(q).is_some_and(|r| r.is_ok()), "{q}");
        }
        assert!(read("how do i find the average of 4 7 and 10").is_none());
    }
}
