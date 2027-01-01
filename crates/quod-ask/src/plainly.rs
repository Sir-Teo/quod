//! The same question the way other people put it: long and polite forms, lists without commas, the thing before what is
//! asked about it, "a stone in kg". These are rules about sentences and not about single phrases. They are tried only when
//! nobody understood the text as it stands, and each wording still has to fit a reader word for word. Only words that mean
//! nothing here are ever left out, so what the page shows as read is the whole question.
use crate::numbers::plain as decimal;
use crate::teller::{first, Pair, Said, Teller, Turn};
use crate::words::{constant, fits, has_word};
use quod_area::unit;
use quod_engine::units;
use quod_num::Rat;

/// So many wordings are tried. A question that nobody understands should not take long either.
const MOST: usize = 80;
/// In front of a question and behind it, without a meaning of their own.
const FRONT: &str = "can you|could you|would you|will you|please|pls|plz|kindly|hey|hi|hello|ok|okay|so|just|quickly|tell me|show me|give me|help me|let me know|i want to know|i would like to know|i'd like to know|i need to know|i want|i need|do you know|i wonder|how do i|how do you|how do we|how can i|how can we|how would i|how would you|how to|what is|what's|whats|what are|what would be|what will be|work out|figure out|find out|find|list|calculate|calc|compute|determine|get|do|the|answer|answer to|solution to|solution of";
const BEHIND: &str = "please|pls|plz|thanks|thank you|thx|for me|right now|if you can|equals|equal|be|worth it";
/// Words that say the same.
const SAME: &[(&str, &str)] = &[
    ("wat", "what"), ("waht", "what"), ("wht", "what"), ("hwo", "how"), ("wich", "which"), ("teh", "the"), ("procent", "percent"), ("prozent", "percent"),
    ("squareroot", "square root"), ("cuberoot", "cube root"), ("sq", "square"), ("sqrd", "squared"), ("kilo", "kg"), ("kilos", "kg"), ("whats", "what is"), ("whos", "who is"), ("who's", "who is"), ("picking", "drawing"), ("choosing", "drawing"), ("selecting", "drawing"), ("pulling", "drawing"),
    ("integrating", "integrate"), ("differentiating", "differentiate"), ("solving", "solve"), ("factoring", "factor"), ("factorising", "factor"), ("factorizing", "factor"), ("expanding", "expand"), ("simplifying", "simplify"), ("converting", "convert"), ("rounding", "round"), ("adding", "add"),
    ("im", "i am"), ("i'm", "i am"), ("ive", "i have"), ("i've", "i have"), ("theres", "there is"), ("there's", "there is"), ("horsepower", "hp"), ("litre", "liter"), ("alphabetize", "sort alphabetically"), ("alphabetise", "sort alphabetically"), ("rect", "rectangle"), ("ke", "kinetic energy"), ("pe", "potential energy"), ("calculator", ""), ("smallest", "minimum"), ("biggest", "largest"), ("inscribed", "in"), ("edges", "sides"),
];
const JOINS: &[&str] = &["of", "for", "in", "by", "from", "with", "at", "on", "between", "to", "into", "as", "than", "per"];
const PARTS: &[&str] = &["half", "third", "quarter", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth"];
const COUNT: &[&str] = &["one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten"];

/// Words, with a text in quotes or a bracket as one of them.
fn split(t: &str) -> Vec<String> {
    let (mut v, mut open, mut quoted): (Vec<String>, i32, bool) = (vec![String::new()], 0, false);
    for c in t.chars() {
        quoted ^= c == '"';
        open += matches!(c, '(' | '[' | '{') as i32 - matches!(c, ')' | ']' | '}') as i32;
        if c.is_whitespace() && !quoted && open <= 0 {
            v.push(String::new());
        } else {
            v.last_mut().unwrap_or(&mut String::new()).push(c);
        }
    }
    v.retain(|w| !w.is_empty());
    v
}
fn is(w: &str, all: &[&str]) -> bool {
    all.iter().any(|a| a.eq_ignore_ascii_case(w))
}
fn digit(w: &str) -> bool {
    w.contains(|c: char| c.is_ascii_digit())
}
fn number(w: &str) -> bool {
    crate::numbers::rational(w.trim_end_matches([',', ';'])).is_some()
}
fn unit_word(w: &str) -> bool {
    unit::unit(w.trim_end_matches(',')).is_some()
}
/// Without the words of politeness around it.
pub(crate) fn polite(t: &str) -> &str {
    let mut t = t.trim();
    loop {
        let was = t;
        t = t.trim_end_matches(['?', '.', ' ', ',', '=']).trim_start_matches([',', ' ', ':']);
        t = if t.ends_with(|c: char| c.is_ascii_digit()) { t } else { t.trim_end_matches('!') };
        for w in FRONT.split('|') {
            if t.get(..w.len()).is_some_and(|h| h.eq_ignore_ascii_case(w)) && t[w.len()..].starts_with([' ', ',']) {
                t = t[w.len()..].trim_start_matches([' ', ',']);
            }
        }
        for w in BEHIND.split('|') {
            let k = t.len().saturating_sub(w.len());
            if k > 0 && t.get(k..).is_some_and(|h| h.eq_ignore_ascii_case(w)) && t[..k].ends_with([' ', ',']) {
                t = t[..k].trim_end_matches([' ', ',']);
            }
        }
        if t == was {
            return t;
        }
    }
}
/// "three quarters plus a half" as 3/4 plus 1/2. "a third side" and "the second half" are no numbers.
fn shares(w: &[String]) -> Option<Vec<String>> {
    let (mut out, mut k, mut found) = (vec![], 0, false);
    while k < w.len() {
        let low = w[k].to_lowercase();
        let n = COUNT.iter().position(|c| *c == low).map(|k| k + 1).or((low == "a").then_some(1)).or(low.parse().ok().filter(|n| (1..100).contains(n)));
        let next = w.get(k + 1).map(|x| x.to_lowercase());
        let part = n.and_then(|n| PARTS.iter().position(|p| next.as_deref().is_some_and(|x| if n == 1 { x == *p } else { x.strip_suffix('s') == Some(p) || *p == "half" && x == "halves" })).map(|p| p + 2));
        let ends = w.get(k + 2).is_none_or(|x| is(x, &["of", "plus", "minus", "times", "and", "divided", "as", "in", "+", "-", "*", "/"]));
        match (n, part.filter(|_| ends)) {
            (Some(n), Some(p)) => {
                out.push(format!("{n}/{p}"));
                found = true;
                k += 2;
            }
            _ => {
                out.push(w[k].clone());
                k += 1;
            }
        }
    }
    found.then_some(out)
}
/// Whole sentences of a shape that everybody uses, and the plain order of the same words.
pub(crate) const SHAPES: &[(&str, &str)] = &[
    ("on a map with|of (a) (scale) (of) * two places|towns|points are * apart (,) how far (is|are) (that|it|they) (really|apart) (in) (reality)", "scale $1 map distance $2 real distance"),
    ("how many * is|are * on a * map", "map distance for $2 at scale $3"),
    ("* are|is * on the map (,) what|whats|what's (is) (the) scale", "$1 / $2"),
    ("(what) (does) (a|the) scale (of) * mean (on) (a) (map)", "scale $1 map distance 1 cm real distance"),
    ("how long|far is a|an|one *", "1 $1 in m"),
    ("how heavy is a|an|one *", "mass of a $1"),
    ("a|an|the * uses|draws|takes * at * (what) (is) its|the power", "power for $2 and $3"),
    ("what does it cost to leave a|an|the * w * on all year at * per kwh", "cost of $1 W for 24 hours a day for 365 days at $3 per kWh"),
    ("how long does a|an|the * gb (game|file|film|movie|video) take to download at|with|over *", "download time $1 GB at $2"),
    ("how long does a|an|the * mb (game|file|film|movie|video) take to download at|with|over *", "download time $1 MB at $2"),
    ("how is * stored (as) (a|an) (ieee) (754) double|float (in) (hex|binary)", "$1 as a 64 bit float"),
    ("population of (people) named|called *", "how many people are named $1"),
    ("(what) (is) (the) latex (code) for|of (the) square root of *", "latex of sqrt($1)"),
    ("write|convert|put|give (me) * in|into|to|as latex", "latex of $1"),
    ("invoice (for|of|over) (number) * including|incl * vat|tax (,) (net) (amount|price|total)", "$1 including $2 vat"),
    ("invoice (for|of|over) (number) * plus * vat|tax (,) (total|gross) (amount|price)", "$1 plus $2 vat"),
    ("invoice number * net * vat|tax *", "$2 plus $3 vat"),
    ("(what|whats|what's) (is) (my) bmi (if) (i) (am|weigh|have) (am|weigh|have) * and|, *", "bmi $1 $2"),
    ("(my) weight is * and|, i am|i'm * tall|high (and|,) what|whats|what's (is) (my) bmi", "bmi $2 $1"),
    ("negative|minus * in|as|to * bits|bit", "-$1 in two's complement with $2 bits"),
    ("(radius) (of) (the) circle inscribed in (a|the) triangle *", "inradius of triangle $1"),
    ("how many edges|lines has|does|are (in) (the|a) complete graph on|with|of * vertices|nodes|points (have)", "number of edges of the complete graph with $1 vertices"),
    ("gamma (function) of|at *", "Gamma[$1]"),
    ("* in|with|over (the) integers", "solve $1 over the integers"),
    ("sort * with|using|by quicksort|mergesort|heapsort|bubblesort", "sort $1"),
    ("crop factor (of) * with|and|on|at (a) *", "$1 times $2"),
    ("two taps|pipes|hoses|pumps fill (a|the) (tank|pool|tub|bath) (in) (in) * and * hours (,) how long (does) (do) (it) (they) (take) (need) together", "one pipe fills a tank in $1 hours another in $2 hours how long together"),
    ("(my) grades are|: * what|whats|what's (is) (my) gpa", "gpa of $1"),
    ("battery (of) * mah at|with * ma", "battery life $1 mAh at $2 mA"),
    ("vowels in *", "count vowels in $1"),
    ("(the) number of times (that) * appears|occurs in *", "count $1 in $2"),
    ("(what|which) (is) (the) position (is) (of) (the) letter *", "position of $1 in the alphabet"),
    ("caesar (cipher) (with) (a) shift (of) * *", "caesar cipher of $2 with shift $1"),
    ("(how) (much) does|do|would * weigh in *", "weight of $1 in $2"),
    ("(the) * of (a|an|the) * is * (,) what|how|find|calculate (is|long|big|wide|high|tall) (is|are) (its|the) *", "$4 of a $2 with $1 $3"),
    ("(a|an|the) * has (a|an) * of * (,) (and) what|find|calculate (is) (its|the) *", "$4 of a $1 with $2 $3"),
    ("where is * minimum|lowest", "minimum of $1"),
    ("where is * largest|highest|maximum", "maximum of $1"),
    ("(what|which) angle has (a|the) sine (of) *", "arcsin($1) in degrees"),
    ("(what|which) angle has (a|the) cosine (of) *", "arccos($1) in degrees"),
    ("(what|which) angle has (a|the) tangent (of) *", "arctan($1) in degrees"),
    ("add * to *:*", "$2 + $1"),
    ("add (up) (together) *", "sum of $1"),
    ("(the) total|sum (of) *", "sum of $1"),
    ("* to|- * less|minus|without (a) (break|pause|lunch) (of) * (break|pause|lunch)", "$1 to $2 with a $3 break"),
    ("* have|has (got) (a) * how many|much *", "$1 $2 how many $3"),
    ("(what) (is) * worth|expressed|measured|written|given in *", "$1 in $2"),
    ("how old is|was (someone|somebody|a) (person) born * on *", "age on $2 if born $1"),
    ("(what) (is) (the) (probability|chance|odds) (of|to) drawing|getting|draw|get (a|an|one) * (ball|marble|sweet|sock|counter) from|out-of (a|the) (bag|box|urn|jar) (with|of|containing) *", "bag with $2 probability of $1"),
    ("function *", "$1"),
    ("how many * does|do * have", "number of $1 of $2"),
    ("how many * (are) (there) in|fit-in (a|an|the) * tank|box|aquarium|pool|container|suitcase|carton", "volume of a box $2 in $1"),
    ("* to|in|as roman", "$1 in roman numerals"),
    ("(number) (of) business|working|work days in *", "number of working days in $1"),
    ("(my) weight on * if|when (i) weigh|have|am *", "weight of $2 on $1"),
    ("combine|write|put|express|give * as|into|over (a|one) (single|common) fraction|denominator", "Together[$1]"),
    ("combine *", "Together[$1]"),
    ("limit from (the) left (side) of *", "limit of $1 from the left"),
    ("limit from (the) right (side) of *", "limit of $1 from the right"),
    ("(what) (does) * go|tend to when|as x gets|becomes|grows (very) (very) large|big", "limit of $1 as x goes to infinity"),
    ("anagram check * *", "is $1 an anagram of $2"),
    ("differentiate * and find (the) *", "$2 of $1"),
    ("* of *", "$2 in the ratio $1"),
];
fn shaped(t: &str) -> Vec<String> {
    SHAPES.iter().filter_map(|(p, to)| {
        // "2:30" is one word, so a time is asked for in the text itself
        let time = p.ends_with("*:*");
        let c = fits(t, if time { p.trim_end_matches(":*") } else { p }).into_iter().next()?;
        // Only numbers and measures are added up here: 0.6c and 60 db follow laws of their own
        let sum = to.starts_with("sum of") && !crate::words::parts(c[0]).iter().all(|x| number(x) || measured(x));
        let ratio = to.contains("in the ratio") && !c[0].contains(':');
        // One formula, and not "3 and 4"
        let formula = !to.starts_with("Together") || c[0].contains('/') && crate::words::math(c[0]).is_some() && !has_word(c[0], &["and"]);
        (!sum && !ratio && formula && (!time || c[1].contains(':'))).then(|| c.iter().enumerate().fold(to.to_string(), |s, (k, x)| s.replace(&format!("${}", k + 1), x.trim_end_matches(['.', ',']))))
    }).collect()
}
/// "a stone in kg", "teaspoons in a tablespoon", "knots to km/h 20".
fn units(w: &[String]) -> Vec<String> {
    let mut out = vec![];
    let join = |v: &[String]| v.join(" ");
    let named = |v: &[String]| !v.is_empty() && v.len() < 4 && unit_word(&join(v));
    let w: Vec<String> = w.iter().enumerate().filter(|(k, x)| !(*k < 2 && is(x, &["how", "many", "much"]))).map(|x| x.1.clone()).collect();
    for k in (1..w.len()).filter(|k| is(&w[*k], &["in", "to", "into", "per"])) {
        let (a, b) = (&w[..k], &w[k + 1..]);
        let one = |v: &[String]| v.first().is_some_and(|x| is(x, &["a", "an", "one"])) && named(&v[1..]);
        if one(a) && named(b) {
            out.push(format!("1 {} in {}", join(&a[1..]), join(b)));
        }
        let a: Vec<String> = a.iter().filter(|x| !is(x, &["are", "there", "is"])).cloned().collect();
        if named(&a) && one(b) {
            out.push(format!("1 {} in {}", join(&b[1..]), join(&a)));
        }
        // "stone to kg 11 stone 4" names the first unit again, and 4 are pounds
        if named(&a) && b.len() > 2 && b[b.len() - 2] == a[a.len() - 1] && matches!(a[a.len() - 1].as_str(), "stone" | "feet" | "foot") && number(&b[b.len() - 1]) && number(&b[b.len() - 3]) && named(&b[..b.len() - 3]) {
            out.push(format!("{} {} {} {} in {}", b[b.len() - 3], join(&a), b[b.len() - 1], if a[a.len() - 1] == "stone" { "lb" } else { "in" }, join(&b[..b.len() - 3])));
        }
        if named(&a) && b.len() > 1 && number(&b[b.len() - 1]) && named(&b[..b.len() - 1]) {
            out.push(format!("{} {} in {}", b[b.len() - 1], join(&a), join(&b[..b.len() - 1])));
        }
    }
    out
}
fn edge(w: &str) -> bool {
    w.split_once('-').is_some_and(|(a, b)| [a, b].iter().all(|x| (1..4).contains(&x.len()) && x.chars().all(char::is_alphanumeric)))
}
/// "add up 3 5 8 9" and "sort banana cherry apple": a list that is only lined up.
fn listed(w: &[String]) -> Option<String> {
    let runs = |from: usize| w[from..].iter().take_while(|x| number(x) && !x.ends_with(',')).count();
    if let Some(k) = (0..w.len()).find(|k| runs(*k) > 2) {
        let n = runs(k);
        // "3 5 and 8", and not "3 5 8 cm"
        return (k + n == w.len() || w[k + n].len() > 2).then(|| [&w[..k], &[w[k..k + n].join(", ")], &w[k + n..]].concat().join(" "));
    }
    // "a-b 1 b-c 2 a-c 3": edges with their lengths
    if let Some(k) = w.iter().position(|x| edge(x)) {
        let n = w[k..].chunks(2).take_while(|p| p.len() == 2 && edge(&p[0]) && number(&p[1]) && !p[1].ends_with(',')).count();
        if n > 1 {
            let list: Vec<String> = w[k..k + 2 * n].chunks(2).map(|p| p.join(" ")).collect();
            return Some([&w[..k], &[list.join(", ")], &w[k + 2 * n..]].concat().join(" "));
        }
    }
    let verb = w.first().filter(|x| is(x, &["sort", "order", "arrange", "put", "join", "alphabetically"]))?;
    let from = 1 + is(w.get(1)?, &["alphabetically"]) as usize;
    let rest = &w[from..];
    (rest.len() > 2 && !rest.iter().any(|x| x.contains([',', '"', '[', '{']) || digit(x) || is(x, JOINS) || is(x, &["and", "the", "a", "this", "these", "words", "numbers"]))).then(|| [&[verb.clone()], &w[1..from], &[rest.join(", ")]].concat().join(" "))
}
/// The pieces that a question is made of: what is asked for, and each value or thing with the word that joins it.
fn pieces(w: &[String]) -> Vec<String> {
    let mut v: Vec<Vec<String>> = vec![];
    let mut range = false;
    for (k, x) in w.iter().enumerate() {
        // "30 by 40 cm" is one size
        let size = is(x, &["by"]) && k > 0 && (digit(&w[k - 1]) || k > 1 && digit(&w[k - 2])) && w.get(k + 1).is_some_and(|x| digit(x));
        // and "5 of 20" one count: with "of 20" elsewhere it would be another
        let count = is(x, &["of"]) && k > 0 && number(&w[k - 1]) && w.get(k + 1).is_some_and(|x| number(x));
        let start = is(x, JOINS) && !(range && is(x, &["to"])) && !size && !count;
        // "from 80 to 92 percent change": behind a value begins something else, if it is no unit of it
        let after = k > 0 && digit(&w[k - 1]) && !w[k - 1].ends_with(',') && !digit(x) && x.chars().all(char::is_alphabetic) && x.len() > 2 && !unit_word(x) && !is(x, &["and", "years", "days", "plus", "minus", "times"]);
        if k == 0 || start || after {
            range = is(x, &["from", "between"]);
            v.push(vec![]);
        }
        if let Some(p) = v.last_mut() {
            p.push(x.clone());
        }
    }
    v.into_iter().map(|p| p.join(" ")).collect()
}
/// The same pieces in every order, and what stands last put in front.
fn orders(w: &[String]) -> Vec<String> {
    let mut out = vec![];
    // "how many ways can 3 people choose 10 books": what is counted hangs on the order of the words, and another one asks something else
    if w.iter().any(|x| is(x, &["many"])) && w.iter().any(|x| is(x, &["ways", "orders", "codes", "passwords", "pins", "words", "teams", "committees", "arrangements"])) {
        return out;
    }
    let p = pieces(w);
    let n = p.len();
    if (2..=4).contains(&n) {
        let mut all: Vec<Vec<usize>> = vec![vec![]];
        for _ in 0..n {
            all = all.iter().flat_map(|o| (0..n).filter(|k| !o.contains(k)).map(|k| [&o[..], &[k]].concat()).collect::<Vec<_>>()).collect();
        }
        // What has no joining word is what the question is about, and "to cm" needs something in front of it. "in" at the start would be inches
        out.extend(all.iter().skip(1).filter(|o| p.iter().all(|x| !x.is_empty()) && !["to ", "in "].iter().any(|w| p[o[0]].starts_with(w)))
            // nor behind a number that had something else behind it
            .filter(|o| o.windows(2).all(|k| k[1] == k[0] + 1 || !p[k[1]].starts_with("in ") || !p[k[0]].ends_with(|c: char| c.is_ascii_digit()))).map(|o| o.iter().map(|k| p[*k].as_str()).collect::<Vec<_>>().join(" ")));
    }
    // The values stand last: "sort from high to low 4, 8, 1", "volume cone 3 7"
    let value = |x: &String| digit(x) || x.ends_with(',') || x.contains(['(', '[', '{', '"', '=']);
    if let Some(k) = w.iter().position(value).filter(|k| (1..8).contains(k)) {
        let (head, tail) = (&w[..k], w[k..].join(" "));
        for j in 1..head.len() {
            out.push([&head[..j], std::slice::from_ref(&tail), &head[j..]].concat().join(" "));
        }
        out.extend([format!("{} of {tail}", head.join(" ")), format!("{tail} {}", head.join(" "))]);
    }
    // "mothers day 2027" asks when it is
    if let [day, year] = &w[w.len().saturating_sub(2)..] {
        if is(day, &["day", "eve", "sunday", "monday", "friday", "easter", "christmas", "new-year"]) && year.len() == 4 && year.chars().all(|c| c.is_ascii_digit()) {
            out.push(format!("when is {}", w.join(" ")));
        }
    }
    // "unix timestamp to date 1700000000"
    if let Some(k) = w.iter().position(|x| is(x, &["to"])).filter(|k| *k > 0 && w.len() == k + 3 && number(&w[k + 2])) {
        out.push(format!("{} {}", w[..k].join(" "), w[k + 2]));
    }
    // "paris to rome distance", "cone r=5 h=12 surface"
    for n in 1..=2 {
        if w.len() > n + 1 && !is(&w[w.len() - n - 1], JOINS) && w[w.len() - n..].iter().all(|x| x.len() > 2 && x.chars().all(char::is_alphabetic) && !is(x, JOINS)) {
            let (a, b) = (w[..w.len() - n].join(" "), w[w.len() - n..].join(" "));
            let thing = if is(&w[0], &["a", "an", "the"]) { "" } else { "a " };
            out.extend([format!("{b} from {a}"), format!("{b} of {a}"), format!("{b} of {thing}{a}"), format!("{b} {a}")]);
        }
    }
    out
}
// ---------- what would be read wrongly as it stands ----------
/// Tables and roads, in a text of any length.
pub(crate) const BEFORE: &[Teller] = &[
    Teller { name: "empty table", specimen: "md5 of the empty string", read: |t| crate::sentences::empty(t).into() },
    Teller { name: "table on a line", specimen: "table name,score: Ann,12; Bob,15; Cid,9; how many rows", read: |t| one_line(t).into() },
    Teller { name: "roads", specimen: "driving distance from paris to berlin", read: |t| roads(t).into() },
];
/// One after the other, for a text on one line that is no story of many sentences.
pub(crate) const TURNED: &[Teller] = &[
    Teller { name: "asked", specimen: "what must I add to 37 to get 100", read: crate::asks::same::read },
    Teller { name: "roles", specimen: "average of 80 and 90 weighted 2 and 3", read: crate::roles::read },
    Teller { name: "abroad", specimen: "845 : 7 schriftlich", read: |t| crate::abroad::read(t).into() },
    Teller { name: "aloud", specimen: "twice the sum of 3 and 4", read: |t| crate::aloud::read(t).into() },
    Teller { name: "meant", specimen: "two thirds of 90 plus 6", read: |t| crate::said::meant(t).into() },
    Teller { name: "sentences", specimen: "is 2/4 fully simplified", read: |t| crate::sentences::turned(t).into() },
    Teller { name: "bases", specimen: "write 2027 in binary and in hexadecimal", read: |t| bases(t).into() },
    Teller { name: "comma", specimen: "mean of 1,5; 2,5", read: |t| comma(t).into() },
    Teller { name: "pause", specimen: "which is longer, the Rhine or the Danube", read: |t| pause(t).into() },
    Teller { name: "powers", specimen: "1500 sq ft in m2", read: |t| powers(t).into() },
    Teller { name: "grouped", specimen: "largest number in 1,234, 999, 12", read: |t| grouped(t).into() },
    Teller { name: "slipped", specimen: "sort 1.5, 1,25, 1.05", read: |t| slipped(t).into() },
    Teller { name: "increased", specimen: "80 kg + 10%", read: |t| increased(t).into() },
    Teller { name: "money", specimen: "45 dollars plus 11 dollars", read: |t| money(t).into() },
    Teller { name: "people's unit", specimen: "60 km in 45 min", read: |t| people_unit(t).into() },
    Teller { name: "given", specimen: "F=ma m=5 a=2", read: |t| given(t).into() },
    Teller { name: "shaped", specimen: "what is MCMXCIX", read: |t| shaped_first(t).into() },
    // EARLY and TAIL, which look at one sign each
    Teller { name: "early", specimen: "17 mod -5", read: |t| crate::late::early(t).into() },
];
/// Texts that a reader would understand, but not as they are meant: the text that says so, and what the page says about it.
pub fn turned(t: &str) -> Option<Said> {
    let t = t.trim().trim_end_matches(['?', ' ']);
    let long = t.len() > 300 || t.contains(['\n', '"']);
    match first("before", BEFORE, t) { Turn::No if !long => first("turned", TURNED, t), x => x }.said()
}
/// The roads are not known here, and the answer has to say that it is not about them.
fn roads(t: &str) -> Option<Pair> {
    let c = fits(t, "(what) (is) (the) driving|road|route|walking|cycling|car distance between|from * and|to *").into_iter().next()?;
    Some((format!("distance between {} and {}", c[0], c[1]), Some("This is the straight line. The way by road is longer, and no table of roads is known here".into())))
}
/// "table size,city,price: 10,Oslo,3; 20,Rome,5; does price depend on size": a table typed on one line, with its question behind it.
fn one_line(t: &str) -> Option<String> {
    if t.contains('\n') { return None }
    let r = ["table ", "table: ", "data ", "data: ", "csv ", "csv: "].iter().find_map(|p| t.strip_prefix(p)).unwrap_or(t);
    let (head, rest) = r.split_once(':')?;
    let cells = |x: &str| x.split(',').count();
    let n = cells(head);
    let names = |x: &str| x.split(',').all(|c| c.trim().starts_with(char::is_alphabetic) && c.trim().split(' ').count() < 4);
    if n < 2 || !names(head) { return None }
    let mut v: Vec<String> = rest.split(';').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect();
    let asks = |x: &str| is(x.split([' ', ':']).next().unwrap_or(""), &["what", "which", "who", "how", "does", "do", "is", "are", "mean", "average", "median", "max", "min", "maximum", "minimum", "sum", "total", "plot", "sort", "slope", "correlation", "regression", "difference", "count", "where", "find", "show", "show", "p", "relative", "odds"]);
    let last = v.pop()?;
    // The question stands behind a semicolon, a point, or right behind the last value
    let question = if cells(&last) != n || asks(&last) { last } else {
        let k = last.rfind(',')?;
        let (value, q) = last[k + 1..].trim().split_once(' ')?;
        if !asks(q) { return None }
        v.push(format!("{},{}", &last[..k], value.trim_end_matches('.')));
        q.to_string()
    };
    (v.len() > 1 && v.iter().all(|r| cells(r) == n) && question.contains(' ')).then(|| format!("{}\n{}\n{question}", head.trim(), v.join("\n")))
}
/// "write 2027 in binary and in hexadecimal": one number and several bases. Taken apart, the second base would be the one it is written in.
fn bases(t: &str) -> Option<String> {
    let low = t.trim_end_matches(['.', '!']).to_lowercase();
    let r = ["what is ", "write down ", "write ", "give ", "put ", "express ", "represent ", "convert ", "change ", "turn ", "show "].iter().find_map(|w| low.strip_prefix(w)).unwrap_or(&low);
    let r = r.strip_prefix("the number ").unwrap_or(r);
    let (n, to) = [" in ", " to ", " into "].iter().filter_map(|w| r.split_once(w)).min_by_key(|x| x.0.len())?;
    let n = n.replace(',', "");
    if !n.starts_with(|c: char| c.is_ascii_digit() || c == '-') || !n.chars().all(|c| c.is_ascii_digit() || matches!(c, '-' | '.' | '/')) { return None }
    let base = |p: &str| -> Option<i64> {
        let p = ["in ", "to ", "into ", "as "].iter().find_map(|w| p.trim().strip_prefix(w)).unwrap_or(p.trim());
        match p { "binary" => Some(2), "octal" => Some(8), "decimal" => Some(10), "hex" | "hexadecimal" => Some(16), p => p.strip_prefix("base ")?.parse().ok().filter(|b| (2..=36).contains(b)) }
    };
    let all: Vec<i64> = to.replace(" and ", ",").split(',').filter(|p| !p.trim().is_empty()).map(base).collect::<Option<_>>()?;
    (all.len() > 1).then(|| format!("InBases[{n}, {{{}}}]", all.iter().map(i64::to_string).collect::<Vec<_>>().join(", ")))
}
/// "who is older, joe biden or donald trump": the comma belongs to none of the names.
fn pause(t: &str) -> Option<Pair> {
    let (a, b) = t.split_once(", ")?;
    let w: Vec<&str> = a.split(' ').collect();
    let asks = matches!(w[..], [q, is, _] if self::is(q, &["who", "which", "what"]) && self::is(is, &["is", "was", "are", "were", "came", "lived"]));
    (asks && !b.contains(',') && b.contains(" or ")).then(|| (format!("{a} {b}"), None))
}
/// "1500 sq ft in m2" and "2 h 50": a unit with its power behind it, and minutes behind hours.
fn powers(t: &str) -> Option<Pair> {
    let w: Vec<&str> = t.split(' ').collect();
    let mut found = false;
    let v: Vec<String> = w.iter().enumerate().map(|(k, x)| {
        let (before, next) = (k.checked_sub(1).map_or("", |k| w[k]), w.get(k + 1).copied().unwrap_or(""));
        let after = |x: &str| number(before) || !x.is_empty() && is(before, &["in", "to", "into", "per", "as"]);
        if let Some(u) = x.strip_suffix(['2', '3']).filter(|u| is(u, &["mm", "cm", "dm", "m", "km", "in", "ft", "yd", "mi"]) && after(u) && !next.starts_with('=')) {
            found = true;
            return format!("{u}^{}", &x[u.len()..]);
        }
        let minutes = x.len() == 2 && x.parse::<u8>().is_ok_and(|m| m < 60) && matches!(before, "h" | "hours" | "hour" | "hrs") && k > 1 && number(w[k - 2]);
        if minutes && (next.is_empty() || is(next, &["to", "+", "-", "plus", "minus", "and", "from", "before", "after"])) {
            found = true;
            return format!("{x} min");
        }
        x.to_string()
    }).collect();
    found.then(|| (v.join(" "), None))
}
/// "45 dollars plus 11 dollars" and "3 times $4.50" as they are typed into a calculator: amounts in one currency, numbers and
/// signs, and nothing else.
fn money(t: &str) -> Option<Pair> {
    let (mut sign, mut said) = ("", false);
    let mut out: Vec<String> = vec![];
    let low = t.to_lowercase().replace(" divided by ", " / ").replace(" multiplied by ", " * ");
    for x in low.split(' ').filter(|x| !x.is_empty()) {
        let own = match x { "dollar" | "dollars" | "bucks" => "$", "euro" | "euros" => "€", _ => x.get(..x.chars().next()?.len_utf8()).filter(|c| matches!(*c, "$" | "€" | "£")).unwrap_or("") };
        if !own.is_empty() && !std::mem::replace(&mut sign, own).trim_start_matches(own).is_empty() {
            return None;
        }
        match x {
            "plus" | "minus" | "times" => {
                said = true;
                out.push(match x { "plus" => "+", "minus" => "-", _ => "*" }.into());
            }
            "+" | "-" | "*" | "/" => out.push(x.into()),
            _ if x.strip_prefix(own).is_some_and(number) => out.push(x.into()),
            _ if !own.is_empty() && out.last().is_some_and(|n| number(n)) => {
                said = true;
                let n = out.pop()?;
                out.push(format!("{own}{n}"));
            }
            _ => return None,
        }
    }
    // Signs and amounts take turns
    let turns = out.len() > 2 && out.len() % 2 == 1 && out.iter().enumerate().all(|(k, x)| (k % 2 == 1) == matches!(x.as_str(), "+" | "-" | "*" | "/"));
    (said && !sign.is_empty() && turns).then(|| (out.join(" "), None))
}
/// Is it written by the rules? LCD and DIM are something else.
pub(crate) fn roman(t: &str) -> bool {
    let mut t = t.trim_start_matches('M');
    for (one, five, ten) in [('C', 'D', 'M'), ('X', 'L', 'C'), ('I', 'V', 'X')] {
        let less = [format!("{one}{ten}"), format!("{one}{five}")];
        t = match less.iter().find_map(|p| t.strip_prefix(p.as_str())) {
            Some(rest) => rest,
            None => (0..3).fold(t.strip_prefix(five).unwrap_or(t), |t, _| t.strip_prefix(one).unwrap_or(t)),
        };
    }
    t.is_empty()
}
fn shaped_first(t: &str) -> Option<Pair> {
    let bare = fits(t, "(what) (is|are|does) (the) (roman) (number|numeral) * (mean|stand) (for)").into_iter().flatten().next().unwrap_or(t);
    // XIV is a number, and I, V or CD may be anything
    if bare.len() > 2 && roman(bare) {
        return Some((format!("{bare} as a number"), Some(format!("{bare} is read as a Roman numeral"))));
    }
    // "2 GB 50 Mbps": so much, on such a line
    if let [n, u, m, v] = t.split(' ').collect::<Vec<_>>()[..] {
        if number(n) && number(m) && is(u, &["kb", "mb", "gb", "tb"]) && (is(v, &["kbps", "mbps", "gbps"]) || is(v.strip_suffix("/s").unwrap_or(""), &["kb", "mb", "gb", "kbit", "mbit", "gbit"])) {
            return Some((format!("download time for {n} {u} at {m} {v}"), None));
        }
    }
    // The page of a solved inequality has the number line
    for p in ["(draw|show|plot|graph) (a|the|on) (a|the) number line (of|for|with|showing) *", "(draw|show|plot|graph) * on a|the number line"] {
        if let Some(c) = fits(t, p).first().map(|c| c[0]).filter(|c| c.contains(['<', '>', '≤', '≥'])) {
            return Some((format!("solve {c}"), None));
        }
    }
    // Whoever asks what a Roman numeral is in Roman numerals wants to know its value
    if let Some(n) = fits(t, "(what) (is) * in|as|to roman (numerals|numeral|numbers|number)").first().map(|c| c[0]).filter(|n| n.chars().all(|c| "MDCLXVI".contains(c))) {
        return Some((format!("{n} as a number"), None));
    }
    // "count words: the cat sat" counts words, and not the word "words"
    let counted = ["words", "letters", "vowels", "consonants", "characters", "syllables", "sentences"];
    if let Some((what, rest)) = t.split_once(' ').filter(|(c, _)| c.eq_ignore_ascii_case("count")).and_then(|(_, r)| r.strip_prefix("the ").unwrap_or(r).split_once([' ', ':'])).filter(|(w, _)| is(w, &counted)) {
        let mut rest = rest.trim_start_matches([' ', ':']);
        for w in ["in ", "of ", "this ", "the ", "following ", "text", "sentence", "string", ":", " "] {
            rest = if (rest.starts_with("the ") || rest.starts_with("this ")) && !["text", "sentence", "string", "following"].iter().any(|x| rest.split(' ').nth(1).is_some_and(|y| y.starts_with(x))) { rest } else { rest.strip_prefix(w).unwrap_or(rest) };
        }
        return Some((format!("how many {what} are in \"{}\"", rest.trim()), None));
    }
    // The commas are part of a text whose words or letters are counted
    if let Some(c) = fits(t, "how many words|letters|vowels|consonants|characters|syllables (are) (there) in *").first().map(|c| c[0]).filter(|c| c.contains(',') && !c.contains(['{', '['])) {
        return Some((format!("{} \"{c}\"", t[..t.len() - c.len()].trim()), None));
    }
    // 9:15 - 17:45 is a time from one to the other, and 17:15 - 8:45 a difference
    let time = |t: &str| t.split_once(':').filter(|(_, m)| m.len() == 2).and_then(|(h, m)| Some(60 * h.parse::<u32>().ok()? + m.parse::<u32>().ok()?)).filter(|t| *t <= 1440);
    if let Some((a, b)) = t.split_once(['-', '–']).map(|(a, b)| (a.trim(), b.trim())).filter(|(a, b)| time(a).zip(time(b)).is_some_and(|(a, b)| a < b)) {
        return Some((format!("{a} to {b}"), None));
    }
    // Between two sets the x is no letter
    if let Some((a, b)) = ["} x {", "}x{", "} × {", "}×{"].iter().find_map(|x| t.split_once(x)).filter(|(a, b)| a.starts_with('{') && b.ends_with('}') && !a.contains('}') && !b.contains('{')) {
        return Some((format!("cartesian product of {a}}} and {{{b}"), None));
    }
    // The bars of 3 + 4i go around both parts
    if let Some(c) = fits(t, "(what) (is) (the) absolute|abs|modulus|magnitude (value) (of) *").first().map(|c| c[0]).filter(|c| c.contains(['+', '-']) && !c.starts_with('(')) {
        if constant(c).is_some_and(|e| e.any(&mut |x| x.is_sym("I"))) {
            return Some((format!("modulus of {c}"), None));
        }
    }
    if let Some(c) = fits(t, "(the) length|size (of) *").first().map(|c| c[0]).filter(|c| c.contains(',') && c.starts_with(['[', '{']) && c.ends_with([']', '}'])) {
        return Some((format!("how many numbers are in {}", c.trim_matches(['[', ']', '{', '}'])), None));
    }
    for (short, long) in [("min", "minimum"), ("max", "maximum")] {
        if let Some(c) = fits(t, &format!("(the) {short} (of) *")).first().map(|c| c[0].trim_matches(['[', ']', '{', '}', '(', ')'])).filter(|c| c.contains(',') && c.split(',').all(|x| number(x.trim()))) {
            return Some((format!("{long} of {c}"), None));
        }
    }
    if let Some(c) = fits(t, "(write|express|convert|put|what) (is) * (as) (a) (fraction) in|to (its|the) simplest|lowest|reduced form|terms").first().map(|c| c[0].trim_end_matches(" as a fraction")).filter(|c| c.contains('.') && number(c)) {
        return Some((format!("{c} as a fraction"), None));
    }
    None
}
/// 3,5 km and 2,5 % as most of Europe writes them. Only in front of a unit: 1,2 may be two numbers, and 1,234 m is over a thousand.
fn comma(t: &str) -> Option<Pair> {
    let w: Vec<&str> = t.split(' ').collect();
    let digits = |t: &str| !t.is_empty() && t.chars().all(|c| c.is_ascii_digit());
    // 1,5; 2,5 has another sign between the numbers, and 3,3 0,5; 5,0 1,1 is a table of pairs
    let pairs = w.windows(2).any(|p| p.iter().all(|x| x.starts_with(|c: char| c.is_ascii_digit())) && !p[0].ends_with(';'));
    let semicolons = t.contains("; ") && !t.contains(", ") && !t.contains(['(', '[']) && !pairs;
    // solve 1,5 x = 3
    let factor = |k: usize| t.contains('=') && w.get(k + 1).is_some_and(|x| x.len() == 1 && x.starts_with(char::is_alphabetic)) && (k == 0 || matches!(w[k - 1], "solve" | "+" | "-"));
    let mut said = None;
    let v: Vec<String> = w.iter().enumerate().map(|(k, x)| {
        let n = x.trim_end_matches(';').trim_end_matches(|c: char| c.is_alphabetic() || matches!(c, '%' | '°'));
        let unit = if n.len() < x.len() { x[n.len()..].to_string() } else { w.get(k + 1).unwrap_or(&"").trim_end_matches(',').to_string() };
        match n.split_once(',').filter(|(a, b)| digits(a) && digits(b) && b.len() != 3 && (unit == "%" || !unit.is_empty() && unit_word(&unit) || semicolons || factor(k))) {
            Some((a, b)) => {
                said.get_or_insert(format!("{n} is read as {a}.{b}, with a decimal comma"));
                format!("{a}.{b}{}", &x[n.len()..])
            }
            None => x.to_string(),
        }
    }).collect();
    said.map(|s| (v.join(" "), Some(s)))
}
/// 1,234, 999, 12: a comma without a space behind it belongs to the number, if the others have one.
fn grouped(t: &str) -> Option<Pair> {
    let from = t.find(|c: char| c.is_ascii_digit())?;
    let v: Vec<&str> = t[from..].split(", ").collect();
    let fine = |n: &str| n.split(',').enumerate().all(|(k, p)| p.chars().all(|c| c.is_ascii_digit()) && if k == 0 { (1..=3).contains(&p.len()) } else { p.len() == 3 });
    let ok = v.len() > 1 && v.iter().all(|n| if n.contains(',') { fine(n) } else { number(n) }) && v.iter().any(|n| n.contains(','));
    ok.then(|| (format!("{}{}", &t[..from], v.iter().map(|n| n.replace(',', "")).collect::<Vec<_>>().join(", ")), Some("A comma without a space behind it stands between thousands here, so 1,234 is one number".into())))
}
/// 1.5, 1,25, 1.05: two numbers, or one with a comma for the point. Nobody can tell, so the page says which it was.
fn slipped(t: &str) -> Option<Pair> {
    let short = |w: &str| w.split(',').count() == 2 && w.split(',').all(|p| (1..3).contains(&p.len()) && p.chars().all(|c| c.is_ascii_digit()));
    let w: Vec<&str> = t.split([' ', '[', '{', '(', ']', '}', ')']).map(|w| w.trim_end_matches(',')).filter(|w| digit(w)).collect();
    let odd: Vec<&str> = w.iter().copied().filter(|w| short(w)).collect();
    // (1,2), (3,4) are points
    let others = t.contains(", ") && !t.contains(['(', '[']) && (odd.len() == w.len() && w.len() > 1 || w.iter().any(|w| w.contains('.') && number(w)));
    let (a, b) = odd.first()?.split_once(',').filter(|_| others)?;
    let apart = odd.iter().fold(t.to_string(), |t, w| t.replacen(w, &w.replace(',', ", "), 1));
    Some((apart, Some(format!("{a},{b} is read as two numbers, {a} and {b}. Write {a}.{b} if you mean one"))))
}
/// The unit at the end of "80 kg" or "1.5 m", and nothing for a plain number.
fn measured(t: &str) -> bool {
    t.starts_with(|c: char| c.is_ascii_digit() || c == '.') && units::calculate(t).is_some_and(|r| r.is_ok_and(|c| !c.unit.is_empty() && c.unit != "K"))
}
/// 80 kg + 10%: ten percent of the 80 kg.
fn increased(t: &str) -> Option<Pair> {
    let c = fits(t, "(what) (is) * +|-|plus|minus|less|more|and|add|with *").into_iter().find(|c| c[1].ends_with('%') && measured(c[0]))?;
    let sign = t[..t.rfind(c[1])?].trim_end().rsplit(' ').next()?;
    let p = Rat::parse(c[1].trim_end_matches('%').trim())?;
    let down = matches!(sign, "-" | "minus" | "less");
    if matches!(sign, "and" | "with") {
        return None;
    }
    let f = if down { &Rat::from(100) - &p } else { &Rat::from(100) + &p };
    (!f.is_neg()).then(|| (format!("{} * {}", c[0], decimal(&(&f / &Rat::from(100)))), Some(format!("{} is taken as {} of {}", c[1], c[1], c[0]))))
}
/// What people expect the answer in, when they name no unit: 60 km in 45 min in km/h, 2 ft * 3 ft in square feet, 50 mph * 30 min in
/// miles, 2 kW * 3 h in kWh.
fn people_unit(t: &str) -> Option<Pair> {
    if !t.starts_with(|c: char| c.is_ascii_digit()) || !t.contains(['*', '/', '×']) && !t.contains(" in ") && !t.contains(" x ") {
        return None;
    }
    let mut t = t.replace('×', "*");
    if t.contains(" x ") {
        t = t.replace(" x ", " * ");
    }
    let r = units::calculate(&t)?.ok()?;
    // Whoever has named a unit gets that one
    let last = t.rsplit([' ']).next()?;
    if [" in ", " to ", " as ", " into "].iter().any(|w| t.rsplit_once(w).is_some_and(|(_, u)| unit_word(u))) || r.unit == last && !t.contains(['*', '/']) {
        return None;
    }
    let names: Vec<&str> = t.split(|c: char| !(c.is_alphabetic() || c == '/' || c == '°')).map(|w| w.trim_matches('/')).filter(|w| !w.is_empty() && *w != "in").collect();
    let kind = |w: &str| unit::unit(w).map(|u| u.dim);
    let of = |u: &str| kind(u);
    let (length, time, speed, power) = (of("m")?, of("s")?, of("m/s")?, of("W")?);
    let find = |d| names.iter().copied().find(|w| kind(w) == Some(d));
    // 5 L / 100 km is an area only on paper
    let flat = names.iter().all(|w| kind(w) == Some(length));
    let want = match r.kind.as_str() {
        "area" | "volume" if !flat => return None,
        "area" => format!("{}^2", find(length)?),
        "volume" => format!("{}^3", find(length)?),
        "speed" | "velocity" => match find(length)? { "km" | "kilometers" | "kilometres" => "km/h".into(), "mi" | "mile" | "miles" => "mph".into(), _ => return None },
        "length" | "distance" => match find(speed)? { "mph" | "mi/h" => "mi", "km/h" | "kph" | "kmh" => "km", _ => return None }.into(),
        "time" => match find(speed)? { "mph" | "mi/h" | "km/h" | "kph" | "kmh" => "h", _ => return None }.into(),
        "energy" | "energy or torque" | "work" => { find(power).zip(find(time)).filter(|(p, h)| matches!(*p, "W" | "kW" | "MW" | "watt" | "watts" | "kilowatts") && h.starts_with('h'))?; "kWh".into() }
        _ => return None,
    };
    // "45 min" below the line needs no bracket: a number with its unit is one thing
    let t = if r.kind.starts_with("speed") || r.kind == "velocity" { t.replacen(" in ", " / ", 1) } else { t };
    (r.unit != want && units::calculate(&format!("{t} in {want}"))?.is_ok()).then(|| (format!("{t} in {want}"), None))
}
/// F=ma m=5 a=2, and c1v1 = c2v2 with c1 = 2, v1 = 50, c2 = 0.5: a formula and the values of its letters.
fn given(t0: &str) -> Option<Pair> {
    let t = t0.replace('=', " = ").replace([',', ';'], " ");
    let link = |w: &&str| is(w, &["with", "where", "when", "if", "and", "for", "given"]);
    let w: Vec<&str> = t.split_whitespace().filter(|w| !link(w)).collect();
    // From the end: letter = number
    let (mut end, mut known): (usize, Vec<(&str, &str)>) = (w.len(), vec![]);
    let letter = |x: &str| x.len() < 3 && x.starts_with(char::is_alphabetic) && x.chars().skip(1).all(|c| c.is_ascii_digit());
    while end > 3 && w[end - 2] == "=" && number(w[end - 1]) && letter(w[end - 3]) {
        known.push((w[end - 3], w[end - 1]));
        end -= 3;
    }
    let f = &w[..end];
    // The formula is one piece: "x^2 + y^2 if x + y = 5 and x y = 6" has two equations, and its end is no value of y
    if !t.split_whitespace().skip_while(link).take(end).eq(f.iter().copied()) { return None }
    // Behind a comma stand only values: "x + y = 10, x - y = 2" is a system
    let whole = |p: &str| p.split_whitespace().filter(|w| !is(w, &["with", "where", "when", "if", "and", "for", "given"])).count() % 3 == 0;
    if known.is_empty() || f.last()?.ends_with(['+', '-', '*', '/', '^']) || t0.split([',', ';']).skip(1).any(|p| p.contains(['+', '*', '/', '^']) || !whole(&p.replace('=', " = "))) {
        return None;
    }
    if is(f.first()?, &["quadratic", "abc"]) && f[1..].iter().all(|x| is(x, &["formula", "equation", "solve"])) {
        let v = |n: &str| known.iter().find(|k| k.0.eq_ignore_ascii_case(n)).map(|k| k.1);
        return Some((format!("solve ({})x^2 + ({})x + ({}) = 0", v("a")?, v("b")?, v("c")?), Some("a, b and c are the numbers in a x^2 + b x + c = 0".into())));
    }
    if f.iter().filter(|x| **x == "=").count() != 1 || f.len() < 3 || f.len() == 3 && number(f[2]) {
        return None;
    }
    // Letters that stand together are taken apart where the values say how: ma, c1v1
    let c: Vec<char> = f.join(" ").chars().collect();
    let (mut out, mut open, mut k, mut before) = (String::new(), vec![], 0, false);
    while k < c.len() {
        if !c[k].is_alphabetic() {
            before = c[k].is_ascii_digit() || c[k] == ')' || before && c[k] == ' ';
            out.push(c[k]);
            k += 1;
            continue;
        }
        let rest: String = c[k..].iter().collect();
        let run: String = rest.chars().take_while(|c| c.is_alphabetic()).collect();
        if is(&run, &["sin", "cos", "tan", "sqrt", "log", "ln", "exp", "pi", "abs"]) {
            return None;
        }
        let named = known.iter().filter(|n| rest.to_lowercase().starts_with(&n.0.to_lowercase())).max_by_key(|n| (rest.starts_with(n.0), n.0.len()));
        let (n, say) = match named {
            Some((n, v)) if rest.starts_with(n) || !known.iter().any(|k| rest.starts_with(k.0)) => (n.len(), format!("({v})")),
            _ => {
                let n = 1 + c[k + 1..].iter().take_while(|c| c.is_ascii_digit()).count();
                let name: String = c[k..k + n].iter().collect();
                if !open.contains(&name) {
                    open.push(name.clone());
                }
                (n, name)
            }
        };
        out += &format!("{}{say}", if before { "*" } else { "" });
        before = true;
        k += n;
    }
    let [x] = &open[..] else { return None };
    // E and I are numbers here. Where such a letter stands alone, the other side is its value
    let (l, r) = out.split_once('=')?;
    let q = if l.trim() == x { Some(r) } else if r.trim() == x { Some(l) } else { None };
    match q {
        Some(q) if matches!(x.as_str(), "E" | "I" | "e" | "i") => Some((q.trim().into(), Some(format!("This is {x}")))),
        _ if matches!(x.as_str(), "E" | "I" | "e" | "i") => None,
        _ => Some((format!("solve {} for {x}", out.trim()), None)),
    }
}

/// Other wordings of the question, the nearest first.
pub fn others(t: &str) -> Vec<String> {
    if crate::wording::nothing(t).is_some() {
        return vec![];
    }
    // "How to get" and "I need" are politeness in front of one sentence, and what another one says
    let mut sentences = if t.len() > 300 { vec![] } else { crate::sentences::others(polite(t)) };
    if t.len() <= 300 && polite(t) != t {
        let whole: Vec<String> = crate::sentences::others(t).into_iter().filter(|q| !sentences.contains(q)).collect();
        sentences.extend(whole);
    }
    // Whether a coin is fair is no other wording of how likely its flips are, who shares with whom hangs on the order, as does what
    // is drawn from what in a lottery, no dice are none in any order, and what something means is no mean
    // Words of two sentences stay where they are: "Eggs cost 2.40 for 10. What do 25 eggs cost?" is no "25 eggs for 10"
    let two = { let l = t.to_lowercase(); ["how", "what", "when", "which", "who", "where", "is", "are"].iter().any(|w| l.contains(&format!(". {w} "))) };
    if two || t.len() > 300 || has_word(t, &["lottery", "lotto", "alphabet"]) || has_word(t, &["dice"]) && has_word(t, &["0", "no", "zero"]) || t.ends_with(" mean") && has_word(t, &["does", "do", "did"]) || has_word(t, &["split", "share", "shared", "divide", "divided"]) && has_word(t, &["between", "among"]) || t.contains('\n') || has_word(t, &["fair", "biased", "loaded"]) && has_word(t, &["is", "was"]) {
        return sentences;
    }
    let mut out = sentences;
    out.extend(crate::said::said(polite(t)));
    let mut add = |q: String| if !q.is_empty() && q != t && !out.contains(&q) && out.len() < MOST { out.push(q) };
    let clean = polite(t);
    // A colon after words is a pause, one between digits is not
    let mut w: Vec<String> = split(clean).into_iter().map(|x| x.strip_suffix(':').map_or(x.clone(), str::to_string)).collect();
    // "2x3x4" and "20 cm x 30 cm": a sign between measures
    if !has_word(clean, &["solve", "matrix"]) {
        w = w.iter().flat_map(|x| {
            let p: Vec<&str> = x.split(['x', '×']).collect();
            if p.len() > 1 && p.iter().all(|p| number(p)) { p.join(" by ").split(' ').map(str::to_string).collect() } else { vec![x.clone()] }
        }).collect();
        for k in 1..w.len().max(1) - 1 {
            if matches!(w[k].as_str(), "x" | "×") && digit(&w[k + 1]) && (digit(&w[k - 1]) || k > 1 && digit(&w[k - 2]) && unit_word(&w[k - 1])) {
                w[k] = "by".into();
            }
        }
    }
    add(w.join(" "));
    // A timestamp is in UTC anyway
    if has_word(clean, &["timestamp", "unix", "epoch"]) {
        w.retain(|x| !is(x, &["utc", "gmt"]));
    }
    let mut plain: Vec<String> = w.iter().flat_map(|x| SAME.iter().find(|s| s.0.eq_ignore_ascii_case(x)).map_or(vec![x.clone()], |s| s.1.split(' ').filter(|x| !x.is_empty()).map(str::to_string).collect())).collect();
    if let Some(v) = shares(&plain) {
        plain = v;
    }
    let mut forms = vec![w, plain];
    forms.dedup();
    for f in forms.clone() {
        forms.extend(listed(&f).map(|t| split(&t)));
        // 2:15:00 is a length of time where it is counted in minutes
        if let Some(k) = f.iter().position(|x| x.split(':').count() == 3 && x.split(':').all(|p| p.parse::<u32>().is_ok())) {
            let p: Vec<&str> = f[k].split(':').map(|p| p.trim_start_matches('0')).collect();
            let said = p.iter().zip(["h", "min", "s"]).filter(|x| !x.0.is_empty()).map(|(n, u)| format!("{n} {u}")).collect::<Vec<_>>().join(" ");
            forms.push([&f[..k], &split(&said), &f[k + 1..]].concat());
        }
    }
    for f in &forms {
        let t = f.join(" ");
        add(t.clone());
        crate::said::said(&t).into_iter().for_each(&mut add);
        units(f).into_iter().for_each(&mut add);
        shaped(&t).into_iter().for_each(&mut add);
    }
    for f in forms.iter().rev() {
        orders(f).into_iter().for_each(&mut add);
        // "15% in 80", "square root from 9"
        for (k, _) in f.iter().enumerate().filter(|(_, x)| is(x, &["for", "in", "from", "on"])) {
            let mut v = f.clone();
            v[k] = "of".into();
            add(v.join(" "));
        }
        // A letter is given with or without its sign: "r 2 h 10"
        let mut v = f.clone();
        for k in (0..f.len().saturating_sub(1)).rev() {
            if f[k].len() == 1 && f[k].chars().all(char::is_alphabetic) && f[k] != "a" && f[k] != "x" && number(&f[k + 1]) && (k == 0 || !number(&f[k - 1]) || k > 1 && f[k - 2].len() == 1) {
                v.insert(k + 1, "=".into());
            }
        }
        if v.len() > f.len() {
            add(v.join(" "));
        }
    }
    // "square in a circle, radius 4" speaks of no 4 square inches
    let inches = ["square in", "cubic in"].iter().any(|u| t.find(u).is_some_and(|k| !t[..k].trim_end().ends_with(|c: char| c.is_ascii_digit())));
    out.retain(|q| !inches || !["square in", "cubic in"].iter().any(|u| q.ends_with(u)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn said_in_another_way() {
        for (a, b) in [
            ("can you please tell me the area of a circle with radius 3?", "area of a circle with radius 3"), ("a stone in kg", "1 stone in kg"), ("teaspoons in a tablespoon", "1 tablespoon in teaspoons"), ("knots to km/h 20", "20 knots in km/h"),
            ("three fifths of 45", "3/5 of 45"), ("sort from high to low 4, 8, 1", "sort 4, 8, 1 from high to low"), ("add up 3 5 8 9", "sum of 3, 5, 8, 9"), ("from 80 to 92 percent change", "percent change from 80 to 92"),
            ("paris to rome distance", "distance from paris to rome"), ("box 3x7 diagonal", "diagonal of a box 3 by 7"), ("cylinder r 2 h 10", "cylinder r = 2 h = 10"), ("sort: pear, apple", "sort pear, apple"), ("alphabetize banana cherry apple", "sort alphabetically banana, cherry, apple"),
        ] {
            assert!(others(a).contains(&b.to_string()), "{a}: {:?}", others(a));
        }
    }
    #[test]
    fn meant_otherwise() {
        for (a, b) in [
            ("80 kg + 10%", "80 kg * 1.1"), ("80 kg minus 5%", "80 kg * 0.95"), ("60 km in 45 min", "60 km / 45 min in km/h"), ("2 ft * 3 ft", "2 ft * 3 ft in ft^2"), ("50 mph * 30 min", "50 mph * 30 min in mi"), ("2 kW * 3 h", "2 kW * 3 h in kWh"),
            ("F=ma m=5 a=2", "solve F = (5)*(2) for F"), ("c1v1 = c2v2 c1 = 2 v1 = 50 c2 = 0.5", "solve (2)*(50) = (0.5)*v2 for v2"), ("V = IR, I = 2, R = 5", "solve V = (2)*(5) for V"), ("45 dollars plus 11 dollars", "$45 + $11"), ("3 times $4.50", "3 * $4.50"), ("5 euros + 3 euros", "€5 + €3"), ("100 dollars divided by 4", "$100 / 4"), ("quadratic formula a=1 b=-5 c=6", "solve (1)x^2 + (-5)x + (6) = 0"),
            ("sort 1.5, 1,25, 1.05", "sort 1.5, 1, 25, 1.05"), ("mean of 1,5, 2,5", "mean of 1, 5, 2, 5"), ("mean of 1,5; 2,5", "mean of 1.5; 2.5"), ("1500 sq ft in m2", "1500 sq ft in m^2"), ("add 2 h 50 to 9:20", "add 2 h 50 min to 9:20"),
            ("largest number in 1,234, 999, 12", "largest number in 1234, 999, 12"), ("9:15 - 17:45", "9:15 to 17:45"), ("3,5 km in miles", "3.5 km in miles"), ("2,5% of 80", "2.5% of 80"), ("count words: the cat sat", "how many words are in \"the cat sat\""), ("count words in this text: one two", "how many words are in \"one two\""), ("what is IC in roman numerals", "IC as a number"), ("what is MCMXC", "MCMXC as a number"), ("absolute value of 3 + 4i", "modulus of 3 + 4i"), ("min 4, -2, 0", "minimum of 4, -2, 0"), ("0.35 in simplest form", "0.35 as a fraction"), ("number line x > 3", "solve x > 3"), ("2 GB 50 Mbps", "download time for 2 GB at 50 Mbps"), ("show -1 <= x < 4 on a number line", "solve -1 <= x < 4"),
        ] {
            assert_eq!(turned(a).map(|x| x.text).as_deref(), Some(b), "{a}");
        }
        for a in ["5 dollars plus 3 euros", "100 dollars in euros", "45 dollars", "LCD", "what is DIM", "IIII", "1,234 m in km", "mean of 1,2 and 3", "2024 in roman numerals", "count to ten", "100 + 10%", "17:15 - 8:45", "mean of 1,2,3", "1, 200, 3", "60 km in miles", "2 ft * 3 ft in m^2", "x = 3", "a = 1, b = 2", "x + y = 10, x - y = 2", "x + y = 10 x - y = 2", "absolute value of -3", "5 kg * 3 m/s^2", "100 m / 9.58 s", "12 ft", "y = m x + b"] {
            assert_eq!(turned(a), None, "{a}");
        }
    }
    #[test]
    fn nothing_with_a_meaning_is_lost() {
        assert_eq!(polite("how do I look"), "look");
        assert!(shares(&split("the third side of a triangle")).is_none());
        assert_eq!(pieces(&split("volume of a box in litres")), ["volume", "of a box", "in litres"]);
        assert!(others("sort from high to low 4, 8, 1").iter().all(|q| ["sort", "high", "low", "4", "8", "1"].iter().all(|w| q.contains(w))));
    }
}
