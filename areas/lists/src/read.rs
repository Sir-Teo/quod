//! Lists, and what is asked about them, as people write them: `5, 3 and 9`, `Anna, Ben, Zoë`, `[3, 1, 2]`, `the numbers from
//! 1 to 49`, `the third`, `greater than 5`.
use quod_area::unit;
use quod_expr::Expr;
use quod_num::Rat;

/// A list that is written with dots or with "to" is written out up to this length.
const LONGEST: i64 = 1000;
/// Words before a list that say what it is.
const LEAD: &[&str] = &["the", "these", "this", "those", "my", "our", "following", "list", "lists", "set", "sequence", "row", "data", "numbers", "number", "integers", "words", "word", "names", "name", "values", "items", "elements", "letters", "entries", "things", "of", "whole", "from"];
/// Words that belong to a question and to no thing in a list, unless the list stands in brackets or the thing in quotes.
const ASKING: &[&str] = &["in", "of", "from", "to", "by", "with", "without", "than", "that", "which", "is", "are", "was", "has", "have", "does", "do", "how", "what", "where", "who", "not", "but", "then", "when", "if", "into", "at", "for", "as", "it", "its", "them", "they", "each", "every", "all", "any", "both", "or",
    "and", "list", "numbers", "order", "sort", "sorted", "ascending", "descending", "alphabetically", "alphabetical", "randomly", "random", "backwards", "reversed", "reverse", "twice", "times", "the", "a", "an", "only", "using", "ignoring", "so", "please", "find", "remove", "duplicates", "first", "last", "replacement", "repetition", "repetitions", "repeats", "exception"];

fn text(t: &str) -> Expr {
    Expr::str(t.split_whitespace().collect::<Vec<_>>().join(" "))
}
/// Is it one or a few words, and no part of a question?
fn wordy(t: &str) -> bool {
    let plain = |w: &str| w.chars().all(|c| c.is_alphanumeric() || matches!(c, '\'' | '’' | '-' | '.' | '&' | '@' | '_' | '+' | '#')) && w.chars().any(char::is_alphabetic);
    let w: Vec<&str> = t.split_whitespace().collect();
    (1..5).contains(&w.len()) && w.iter().all(|w| plain(w) && !ASKING.contains(w)) && !w[0].starts_with(['-', '.', '+'])
}
/// 40 %, which stays a percentage when it is shown.
fn percent(t: &str) -> Option<Expr> {
    Some(unit::quantity(unit::typed(t.trim().strip_suffix('%')?.trim())?, "%"))
}
/// `1 1/2`
fn mixed(t: &str) -> Option<Expr> {
    let (a, b) = t.split_once(' ')?;
    let (n, d) = b.split_once('/')?;
    let whole = |t: &str| t.trim_start_matches('-').bytes().all(|c| c.is_ascii_digit()).then(|| unit::number(t)).flatten();
    let (a, b) = (whole(a)?, &whole(n)? * &whole(d).filter(|d| !d.is_zero())?.recip());
    Some(Expr::rat(if a.is_neg() { &a - &b } else { &a + &b }))
}
fn formula(t: &str) -> Option<Expr> {
    let e = quod_expr::parse_math(t).ok()?;
    let odd = |t: &Expr| t.as_sym().is_some_and(|s| s.name().chars().count() > 1 && !s.name().starts_with(char::is_uppercase)) || t.as_str().is_some();
    (!e.any(&mut |t| odd(t))).then_some(e)
}
fn quoted(t: &str) -> Option<Expr> {
    [('"', '"'), ('“', '”'), ('\'', '\''), ('‘', '’')].iter().find_map(|(a, b)| t.strip_prefix(*a)?.strip_suffix(*b).filter(|t| !t.contains(*b))).map(Expr::str)
}
/// What people write for one thing and is no word: a number, a quantity, a percentage, a text in quotes, a short list.
fn exactly(t: &str) -> Option<Expr> {
    unit::typed(t.strip_prefix('+').unwrap_or(t)).or_else(|| mixed(t)).or_else(|| quoted(t)).or_else(|| percent(t)).or_else(|| unit::read(t)).or_else(|| if t.starts_with(['{', '[', '(']) { bare(t).and_then(|inside| listed(inside, true, t.starts_with('{'))) } else { None })
}
/// The inside of brackets that belong together.
fn bare(t: &str) -> Option<&str> {
    let b = t.chars().next().filter(|c| "{[(".contains(*c))?;
    let mut depth = 0;
    let end = t.char_indices().find(|(_, c)| { depth += "{[(".contains(*c) as i32 - "}])".contains(*c) as i32; depth == 0 })?.0;
    (end + 1 == t.len() && matches!((b, &t[end..]), ('{', "}") | ('[', "]") | ('(', ")"))).then(|| t[1..end].trim())
}
/// The places of `mark` that stand in no brackets and no quotes.
fn cut<'t>(t: &'t str, mark: &str) -> Vec<&'t str> {
    let (mut v, mut from, mut depth, mut quote) = (vec![], 0, 0, false);
    for (k, c) in t.char_indices() {
        match c {
            '"' => quote = !quote,
            '“' => quote = true,
            '”' => quote = false,
            '{' | '[' | '(' if !quote => depth += 1,
            '}' | ']' | ')' if !quote => depth -= 1,
            _ => {}
        }
        if depth == 0 && !quote && k >= from && t[k..].starts_with(mark) {
            v.push(t[from..k].trim());
            from = k + mark.len();
        }
    }
    v.push(t[from..].trim());
    v
}
/// The pieces of a list. `None` if the commas can mean two things: `1,000, 250`.
fn pieces(t: &str) -> Option<Vec<&str>> {
    for mark in ["\n", ";", "\t"] {
        let v: Vec<&str> = cut(t, mark).into_iter().filter(|p| !p.is_empty()).collect();
        if v.len() > 1 {
            return Some(v);
        }
    }
    let mut v = cut(t, ",");
    if v.len() > 1 {
        // 1,200, 3,400 and 500: a comma with no space behind it belongs to the number, if others have one
        if v[1..].iter().any(|p| p.len() >= 3 && p.starts_with("000")) || t.contains(", ") && cut(t, ", ").len() < v.len() {
            v = cut(t, ", ");
            if v.iter().flat_map(|p| cut(p, " and ")).any(|p| p.contains(',') && !p.starts_with(['{', '[', '(', '"', '“']) && unit::typed(p).is_none()) {
                // 1.5, 1,25, 1.05: one comma is a decimal point or has lost its space, and nobody can tell which
                let half = |p: &str| p.split_once(',').is_some_and(|(a, b)| [a, b].iter().all(|n| !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit())));
                let doubt = v.iter().any(|p| half(p)) && v.iter().any(|p| !p.contains(',') && p.contains('.'));
                v = cut(t, ",");
                if doubt || v[1..].iter().any(|p| p.starts_with("000")) {
                    return None;
                }
            }
        }
    }
    v.pop_if(|l| l.is_empty());
    // "a, b and c", ", and c"; without a comma every "and" stands between two things
    let ands = |p: &'_ str| -> usize { [" and ", " & "].iter().map(|m| cut(p, m).len() - 1).sum() };
    let last = v.pop()?;
    let last = last.strip_prefix("and ").or(last.strip_prefix("& ")).unwrap_or(last);
    if !v.iter().any(|p| ands(p) > 0) {
        let mark = if cut(last, " and ").len() > 1 { " and " } else { " & " };
        let tail = cut(last, mark);
        if v.is_empty() || tail.len() == 2 { v.extend(tail) } else { v.push(last) }
    } else {
        v.push(last);
    }
    // 5 3 9
    if v.len() == 1 {
        let w: Vec<&str> = v[0].split_whitespace().collect();
        if w.len() > 1 && w.iter().all(|w| unit::typed(w).is_some() || quoted(w).is_some()) && mixed(v[0]).is_none() {
            return Some(w);
        }
    }
    Some(v)
}
/// `shut`: it stood in brackets, so nothing of the question is in it.
fn listed(t: &str, shut: bool, braces: bool) -> Option<Expr> {
    if t.is_empty() {
        return shut.then(|| Expr::list(vec![]));
    }
    let p = pieces(t)?;
    if p.iter().any(|p| p.is_empty()) || p.len() < 2 && !shut {
        return None;
    }
    let known: Vec<Option<Expr>> = p.iter().map(|p| exactly(p)).collect();
    let letter = |p: &&str| p.chars().count() == 1 && p.starts_with(char::is_alphabetic);
    let words = |p: &str| if shut { !p.contains(['{', '}', '[', ']', '(', ')', '"', '=']) && p.chars().any(char::is_alphabetic) } else { wordy(p) };
    // Letters alone are texts, and beside a formula they are its letters
    let odd: Vec<Option<Expr>> = p.iter().zip(&known).map(|(p, k)| if k.is_some() || letter(p) || p.len() > 1 && p.chars().all(char::is_alphabetic) && !matches!(*p, "pi" | "Pi" | "Infinity") { None } else { formula(p).filter(|e| e.contains_sym(quod_expr::Sym::new("Pi")) || e.any(&mut |t| t.as_rat().is_some())) }).collect();
    // {a, b} in braces are the names a and b, as the kind List has them
    let names = braces && p.iter().zip(&known).all(|(p, k)| k.is_some() || letter(p));
    let mathematics = names || odd.iter().any(Option::is_some) && !p.iter().zip(&known).zip(&odd).any(|((p, k), o)| k.is_none() && o.is_none() && !letter(p));
    let digit = |p: &str| p.starts_with(|c: char| c.is_ascii_digit());
    let mut out = vec![];
    for (k, x) in known.iter().enumerate() {
        out.push(match x {
            Some(x) => x.clone(),
            None if mathematics => odd[k].clone().or_else(|| formula(p[k]))?,
            // "9 backwards" after 5 and 3 is no thing of the list
            None if (letter(&p[k]) || words(p[k])) && !(digit(p[k]) && known.iter().flatten().any(Expr::is_number)) => text(p[k]),
            None => return None,
        });
    }
    // {1, 2} beside 9 is two questions in one
    if !shut && out.iter().any(Expr::is_list) && !out.iter().all(Expr::is_list) {
        return None;
    }
    // "pear, apple, fig ignoring case", "5, 3, 9 upwards": what follows a list is no thing of it
    if !shut && known.last()?.is_none() && !mathematics {
        let tail = p.last()?.split_whitespace().skip(1).any(|w| w.starts_with(char::is_lowercase));
        if tail && p[..p.len() - 1].iter().all(|p| p.split_whitespace().count() == 1) || known[..p.len() - 1].iter().flatten().any(Expr::is_number) && tail {
            return None;
        }
    }
    Some(Expr::list(out))
}
/// `1 to 10`, `1..10`, `1-49`, `0 to 1 by 0.1`, `a to f`, `1, 2, ..., 10`
fn span(t: &str) -> Option<Expr> {
    let t = t.replace('…', "...");
    let dots: Vec<&str> = t.split("...").collect();
    if let [a, b] = dots[..] {
        let first: Vec<Rat> = a.trim().trim_end_matches(',').split(',').map(|n| unit::number(n.trim())).collect::<Option<_>>()?;
        let last = unit::number(b.trim().trim_start_matches(',').trim())?;
        let step = if first.len() > 1 { &first[1] - &first[0] } else { Rat::from(1) };
        if first.windows(2).any(|w| &w[1] - &w[0] != step) {
            return None;
        }
        return steps(&first[0], &last, &step).filter(|l| l.args().last().and_then(Expr::as_rat) == Some(last));
    }
    let (t, by) = [" in steps of ", " with step ", " step ", " by "].iter().find_map(|w| t.split_once(w).map(|(a, b)| (a, b.trim()))).map_or((&*t, None), |(a, b)| (a, Some(b)));
    let (a, b) = [" to ", " through ", " up to ", " - ", "–", ".."].iter().find_map(|w| t.split_once(w)).or_else(|| t.split_once('-').filter(|(a, b)| [a, b].iter().all(|n| !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit()))))?;
    let (a, b) = (a.trim(), b.trim());
    let one = |t: &str| t.chars().next().filter(|c| c.is_ascii_alphabetic() && t.len() == 1);
    if let (Some(a), Some(b), None) = (one(a), one(b), by) {
        return (a.is_lowercase() == b.is_lowercase() && a < b).then(|| Expr::list((a..=b).map(|c| Expr::str(c.to_string())).collect()));
    }
    let step = by.map_or(Some(Rat::from(1)), unit::number)?;
    // 3-1 may be a score or a sum
    steps(&unit::number(a)?, &unit::number(b)?, &step).filter(|l| l.len() > 1)
}
/// From `a` on in equal steps, not beyond `b`.
pub fn steps(a: &Rat, b: &Rat, step: &Rat) -> Option<Expr> {
    if step.is_zero() || (b - a).is_neg() != step.is_neg() && a != b {
        return None;
    }
    let n = (&(b - a) * &step.recip()).floor().to_i64().filter(|n| *n < LONGEST)?;
    Some(Expr::list((0..=n).map(|k| Expr::rat(a + &(step * &Rat::from(k)))).collect()))
}
pub fn items(t: &str) -> Option<Expr> {
    let mut t = t.trim().trim_end_matches(['?', '.', '!', ':']).trim();
    // "the numbers", "these words:"
    let whole = t;
    // "of" only inside, as in "the list of names": the rank of {{1, 2}, {2, 4}} is nothing about a list
    while let Some((w, rest)) = t.split_once(char::is_whitespace).filter(|(w, _)| LEAD.contains(&w.trim_end_matches(':').to_lowercase().as_str()) && !(t == whole && w.eq_ignore_ascii_case("of"))) {
        t = rest.trim();
        if w.ends_with(':') {
            break;
        }
    }
    // "the scores 88, 92": a word for many things before numbers
    let many = |w: &str| w.ends_with('s') && w.chars().all(char::is_alphabetic) && unit::typed(w).is_none();
    let figures = |l: Expr| !l.args().iter().any(|e| e.as_str().is_some());
    if let Some((_, rest)) = t.split_once(char::is_whitespace).filter(|(w, rest)| many(w.trim_end_matches(':')) && listed(rest.trim(), false, false).is_some_and(figures)) {
        t = rest.trim();
    }
    // [1 2; 3 4] and [5 6; 7 8] are matrices: the semicolon begins a row, and what stands in their rows is no one list
    if t.is_empty() || t.matches('[').count() > 1 && t.contains(';') {
        return None;
    }
    if let Some(s) = span(t) {
        return Some(s);
    }
    match bare(t) {
        // (3) is a number
        Some(inside) => span(inside).or_else(|| listed(inside, true, t.starts_with('{'))).filter(|l| !t.starts_with('(') || l.len() > 1),
        None => listed(t, false, false),
    }
}
/// What is to be left out: a list of things, also of one.
pub fn away(t: &str) -> Option<Expr> {
    let one = thing(t).map(|e| match e.args_of("Alternatives") { Some(a) => Expr::list(a.to_vec()), None => Expr::list(vec![e]) });
    one.or_else(|| items(t))
}
/// One thing that may be in a list. A letter without quotes can be there as a text and as a name.
pub fn thing(t: &str) -> Option<Expr> {
    let t = t.trim();
    if let Some(e) = single(t) {
        return Some(e);
    }
    if let Some(n) = t.strip_suffix("'s").or(t.strip_suffix('s')).and_then(unit::typed) {
        return Some(n);
    }
    if let Some(e) = exactly(t).filter(|e| !e.is_list()) {
        return Some(e);
    }
    if matches!(t, "pi" | "Pi") { Some(Expr::sym("Pi")) } else { wordy(t).then(|| text(t)) }
}
/// A letter is the text "a" or the name a, as it stands in the list.
pub fn single(t: &str) -> Option<Expr> {
    let t = t.trim();
    (t.chars().count() == 1 && t.starts_with(char::is_alphabetic)).then(|| Expr::call("Alternatives", vec![Expr::str(t), Expr::sym(t)]))
}
pub fn is_single(e: &Expr) -> bool {
    e.args_of("Alternatives").is_some_and(|a| a.len() == 2 && a[0].as_str().is_some_and(|t| a[1].is_sym(t)))
}
pub fn is_thing(e: &Expr) -> bool {
    e.is_atom() || matches!(e.head_name(), Some("Quantity" | "Alternatives" | "Entity" | "Power" | "Times" | "Plus"))
}
pub fn thing_said(e: &Expr) -> String {
    let one = |e: &Expr| e.as_str().map_or(e.to_string(), String::from);
    match e.args_of("Alternatives") { Some(a) => a.first().map_or(String::new(), one), None => one(e) }
}
const ORDINALS: &[&str] = &["first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth", "eleventh", "twelfth"];
const CARDINALS: &[&str] = &["one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];
/// `third`, `3rd`, `3`, `last`, `second to last`
pub fn nth(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase();
    let n = |t: &str| ORDINALS.iter().position(|w| *w == t).map(|k| k as i64 + 1).or_else(|| {
        let d = t.trim_end_matches(char::is_alphabetic);
        d.parse::<i64>().ok().filter(|n| *n > 0 && matches!(&t[d.len()..], "" | "st" | "nd" | "rd" | "th") && !d.starts_with('+'))
    });
    if matches!(&*t, "last" | "final") {
        return Some(Expr::from(-1));
    }
    if let Some(k) = [" to last", " from last", " from the end", " last"].iter().find_map(|w| t.strip_suffix(w)).and_then(n) {
        return Some(Expr::from(-k));
    }
    if t == "penultimate" { Some(Expr::from(-2)) } else { n(&t).map(Expr::from) }
}
/// `5`, `2s`, `tens`: how far it is from one number to the next.
pub fn step(t: &str) -> Option<Expr> {
    let t = t.trim();
    let word = |w: &str| CARDINALS.iter().position(|c| *c == w).map(|k| Expr::from(k as i64 + 1));
    let few = t.to_lowercase();
    exactly(t.strip_suffix("'s").or(t.strip_suffix('s')).unwrap_or(t)).filter(|e| e.as_rat().is_some()).or_else(|| word(&few).or_else(|| word(few.strip_suffix("es").unwrap_or(&few))).or_else(|| word(few.strip_suffix('s').unwrap_or(&few))))
}
/// Of "every third": how far it is to the next.
pub fn stride(t: &str) -> Option<Expr> {
    if t.trim() == "other" { Some(Expr::from(2)) } else { nth(t).filter(|n| n.as_i64().is_some_and(|n| n > 0)) }
}
/// `3`, `three`
pub fn count(t: &str) -> Option<Expr> {
    let t = t.trim();
    CARDINALS.iter().position(|w| *w == t.to_lowercase()).map(|k| Expr::from(k as i64 + 1)).or_else(|| t.parse::<u32>().ok().filter(|n| *n > 0 && t.starts_with(|c: char| c.is_ascii_digit())).map(|n| Expr::from(n as i64)))
}
pub fn is_count(e: &Expr) -> bool {
    e.as_int().is_some_and(|n| !n.is_neg() && !n.is_zero())
}
/// Groups of 3: so many, and the last one may have fewer.
pub fn at_most(t: &str) -> Option<Expr> {
    count(t).map(|n| Expr::call("UpTo", vec![n]))
}
/// Pairs: exactly 2.
pub fn just(t: &str) -> Option<Expr> {
    count(t).map(|n| Expr::list(vec![n]))
}
pub fn inner(e: &Expr) -> String {
    e.at(0).map_or(String::new(), |e| e.to_string())
}

// ---------- tests that a person names ----------

const TESTS: &[(&str, &str)] = &[("even", "EvenQ"), ("odd", "OddQ"), ("prime", "PrimeQ"), ("primes", "PrimeQ"), ("positive", "Positive"), ("negative", "Negative"), ("whole", "IntegerQ"), ("integers", "IntegerQ")];
const BOUNDS: &[(&str, &[&str])] = &[
    ("GreaterThan", &["greater than", "larger than", "bigger than", "more than", "higher than", "above", "over", ">"]),
    ("LessThan", &["less than", "smaller than", "lower than", "fewer than", "below", "under", "<"]),
    ("GreaterEqualThan", &["at least", "no less than", ">="]),
    ("LessEqualThan", &["at most", "no more than", "up to", "<="]),
    ("EqualTo", &["equal to"]),
    ("Multiple", &["divisible by", "multiples of", "a multiple of"]),
    ("StartsWith", &["starting with", "start with", "beginning with", "begin with"]),
    ("EndsWith", &["ending with", "ending in", "end with", "end in"]),
    ("Has", &["containing", "contain", "with the letter"]),
    ("Longer", &["longer than"]),
    ("Shorter", &["shorter than"]),
];
/// The test for a multiple, a beginning and so on, as a function of one letter.
fn made(name: &str, x: Expr) -> Expr {
    let v = || Expr::sym("x");
    let f = |e: Expr| Expr::call("Function", vec![v(), e]);
    let long = || Expr::call("StringLength", vec![v()]);
    match name {
        "Multiple" => f(Expr::call("Divisible", vec![v(), x])),
        // The size of the letters matters to nobody who asks for the names with A
        "StartsWith" | "EndsWith" | "Has" => {
            let small = |e: Expr| e.as_str().map(str::to_lowercase).map_or_else(|| Expr::call("ToLowerCase", vec![e.clone()]), Expr::str);
            f(Expr::call(match name { "StartsWith" => "StringStartsQ", "EndsWith" => "StringEndsQ", _ => "StringContainsQ" }, vec![small(v()), small(x)]))
        }
        "Longer" => f(Expr::call("Greater", vec![long(), x])),
        "Shorter" => f(Expr::call("Less", vec![long(), x])),
        _ => Expr::call(name, vec![x]),
    }
}
/// `even`, `greater than 5`, `between 2 and 8`, `divisible by 3`, `not prime`
pub fn test(t: &str) -> Option<Expr> {
    let mut t = t.trim();
    while let Some(r) = ["that are ", "which are ", "that ", "which ", "are "].iter().find_map(|w| t.strip_prefix(w)) {
        t = r.trim();
    }
    if let Some((_, f)) = TESTS.iter().find(|x| x.0 == t.to_lowercase()) {
        return Some(Expr::sym(f));
    }
    if let Some(r) = t.strip_prefix("not ") {
        return test(r).map(|f| Expr::call("Function", vec![Expr::sym("x"), Expr::call("Not", vec![Expr::apply(f, vec![Expr::sym("x")])])]));
    }
    let value = |t: &str| unit::typed(t).or_else(|| unit::read(t)).or_else(|| percent(t));
    if let Some((a, b)) = t.strip_prefix("between ").and_then(|r| r.split_once(" and ")) {
        return Some(Expr::call("Between", vec![Expr::list(vec![value(a.trim())?, value(b.trim())?])]));
    }
    if let Some((n, w)) = t.split_once(" or ").and_then(|(a, b)| Some((value(a.trim())?, b.trim()))) {
        return match w { "more" | "above" | "higher" | "greater" | "larger" => Some(made("GreaterEqualThan", n)), "less" | "below" | "lower" | "fewer" | "smaller" => Some(made("LessEqualThan", n)), _ => None };
    }
    let (name, rest) = BOUNDS.iter().flat_map(|b| b.1.iter().map(move |w| (b.0, *w))).filter_map(|(n, w)| Some((n, w, t.strip_prefix(w)?))).max_by_key(|x| x.1.len()).map(|x| (x.0, x.2.trim()))?;
    match name {
        "StartsWith" | "EndsWith" | "Has" => { let w = rest.trim_start_matches("the letter ").trim(); quoted(w).or_else(|| (wordy(w) || !w.is_empty() && w.chars().all(char::is_alphabetic)).then(|| text(w))).map(|w| made(name, w)) }
        "Longer" | "Shorter" => count([" letters", " characters", " letter"].iter().find_map(|w| rest.strip_suffix(w)).unwrap_or(rest)).map(|n| made(name, n)),
        "Multiple" => count(rest).map(|n| made(name, n)),
        _ => value(rest).map(|n| made(name, n)),
    }
}
/// Is it one of these tests? What was typed as a call may be any function, and `Any` takes that.
pub fn is_test(e: &Expr) -> bool {
    e.as_sym().is_some_and(|s| TESTS.iter().any(|t| t.1 == s.name())) || e.head_name().is_some_and(|h| h == "Between" || BOUNDS.iter().any(|b| b.0 == h)) || e.head_name() == Some("Function")
}
pub fn test_said(e: &Expr) -> String {
    let word = |n: &str| BOUNDS.iter().find(|b| b.0 == n).map_or(String::new(), |b| b.1[0].to_string());
    let show = |e: &Expr| match e.args_of("Quantity") { Some([v, u]) => format!("{v} {}", u.as_str().unwrap_or("")), _ => thing_said(e) };
    if let Some(s) = e.as_sym() {
        return TESTS.iter().find(|t| t.1 == s.name()).map_or(e.to_string(), |t| t.0.into());
    }
    if let Some([r]) = e.args_of("Between") {
        return format!("between {} and {}", r.at(0).as_ref().map_or(String::new(), show), r.at(1).as_ref().map_or(String::new(), show));
    }
    if let Some([_, body]) = e.args_of("Function") {
        if let Some([f]) = body.args_of("Not") {
            return format!("not {}", test_said(f.head()));
        }
        let name = match body.head_name() { Some("Divisible") => "Multiple", Some("StringStartsQ") => "StartsWith", Some("StringEndsQ") => "EndsWith", Some("StringContainsQ") => "Has", Some("Greater") => "Longer", Some("Less") => "Shorter", _ => return e.to_string() };
        return format!("{} {}{}", word(name), body.at(1).as_ref().map_or(String::new(), show), if matches!(name, "Longer" | "Shorter") { " letters" } else { "" });
    }
    match (e.head_name(), e.at(0)) { (Some(h), Some(x)) if !word(h).is_empty() => format!("{} {}", word(h), show(&x)), _ => e.to_string() }
}

// ---------- what things are sorted or put together by ----------

const KEYS: &[(&str, &str)] = &[
    ("length", "StringLength"), ("number of letters", "StringLength"), ("word length", "StringLength"),
    ("last name", "Function[t, Last[StringSplit[t]]]"), ("surname", "Function[t, Last[StringSplit[t]]]"),
    ("first letter", "Function[t, ToLowerCase[StringTake[t, 1]]]"), ("last letter", "Function[t, ToLowerCase[StringTake[t, -1]]]"),
    ("absolute value", "Abs"), ("size without sign", "Abs"), ("last digit", "Function[n, Mod[n, 10]]"), ("digit sum", "Function[n, Total[IntegerDigits[n]]]"), ("sum of digits", "Function[n, Total[IntegerDigits[n]]]"),
];
pub fn key(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase();
    let t = ["their ", "the "].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(&t);
    KEYS.iter().find(|k| k.0 == t).and_then(|k| quod_expr::parse(k.1).ok())
}
pub fn is_key(e: &Expr) -> bool {
    KEYS.iter().any(|k| quod_expr::parse(k.1).is_ok_and(|k| k == *e))
}
pub fn key_said(e: &Expr) -> String {
    KEYS.iter().find(|k| quod_expr::parse(k.1).is_ok_and(|k| k == *e)).map_or(e.to_string(), |k| k.0.into())
}
