//! Counts with a wish: letters that stand first, together or apart; codes with at least one digit; numbers with a 7 in them;
//! a table where two do not want to be neighbours; a team in which somebody has to be, or two will not be together; matches.
//! The sentences are read here word by word: a tail that does not fit as a whole is not read.
use crate::read::number;
use crate::ways::{choose, factorial, int, text, told, whole};
use quod_area::{fold, say, Cx, No, R};
use quod_expr::Expr;
use quod_num::Int;
use std::collections::BTreeMap;

// ---------- letters ----------
type Letters = BTreeMap<char, i64>;
fn letters(t: &str) -> Letters {
    let mut m = Letters::new();
    for c in t.chars().flat_map(char::to_uppercase) { *m.entry(c).or_insert(0) += 1 }
    m
}
fn orders(m: &Letters) -> Int {
    m.values().fold(factorial(m.values().sum()), |r, k| &r / &factorial(*k))
}
const VOWELS: &str = "AEIOU";
/// `{"first", "P"}`, `{"last", "P"}`, `{"together", "vowels"}`, `{"apart", "A"}`, `{"apart", "alike"}`.
fn wish(e: &Expr) -> Option<(String, String)> {
    let (how, who) = (e.at(0)?.as_str()?.to_string(), e.at(1)?.as_str()?.to_uppercase());
    let one = who.chars().count() == 1 && who.chars().all(char::is_alphabetic);
    let good = e.is_list() && e.len() == 2 && match how.as_str() { "first" | "last" => one, "together" => matches!(who.as_str(), "VOWELS" | "CONSONANTS") || one, "apart" => matches!(who.as_str(), "VOWELS" | "CONSONANTS" | "ALIKE") || one, _ => false };
    good.then_some((how, who))
}
pub fn is_wish(e: &Expr) -> bool {
    wish(e).is_some()
}
fn meant(who: &str, c: char) -> bool {
    match who { "VOWELS" => VOWELS.contains(c), "CONSONANTS" => !VOWELS.contains(c), w => w.starts_with(c) }
}
/// How many orders of the letters fulfil the wish.
pub fn count(word: &str, how: &str, who: &str) -> Int {
    let all = letters(word);
    let n: i64 = all.values().sum();
    if how == "first" || how == "last" {
        let mut rest = all;
        let Some(k) = who.chars().next().and_then(|c| rest.get_mut(&c)) else { return Int::ZERO };
        *k -= 1;
        return orders(&rest);
    }
    if who == "ALIKE" {
        // f[j]: orders of the letters so far with j places where two equal ones meet. The next letter comes in b heaps, of which
        // c go between two equal ones and the others elsewhere
        let mut f = vec![Int::ONE];
        let mut m = 0;
        for k in all.values() {
            let mut g = vec![Int::ZERO; f.len() + *k as usize];
            for (j, x) in f.iter().enumerate().filter(|x| !x.1.is_zero()) {
                for b in 1..=*k { for c in 0..=b.min(j as i64) {
                    let ways = &(&choose(k - 1, b - 1) * &choose(j as i64, c)) * &choose(m + 1 - j as i64, b - c);
                    let to = (j as i64 + k - b - c) as usize;
                    g[to] = &g[to] + &(x * &ways);
                } }
            }
            f = g;
            m += k;
        }
        return f[0].clone();
    }
    let (own, rest): (Letters, Letters) = all.into_iter().partition(|(c, _)| meant(who, *c));
    let (k, m) = (own.values().sum::<i64>(), rest.values().sum::<i64>());
    let blocks = if how == "together" { if k == 0 { Int::ONE } else { int(m + 1) } } else { choose(m + 1, k) };
    debug_assert_eq!(n, k + m);
    &(&orders(&rest) * &blocks) * &orders(&own)
}
pub fn letter_wish(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(word), Some((how, who))) = (a[0].as_str(), wish(&a[1])) else { return cx.refuse(No::Input, "The wish is written such as {\"first\", \"P\"}, {\"together\", \"vowels\"} or {\"apart\", \"A\"}") };
    cx.spend(2_000_000)?;
    let all = letters(word);
    if who.chars().count() == 1 && !who.chars().any(|c| all.contains_key(&c)) { return cx.refuse(No::Input, say!("There is no {who} in {word}", who, word)) }
    let v = count(word, &how, &who);
    if who == "VOWELS" || who == "CONSONANTS" { cx.note("The vowels are A, E, I, O and U; every other letter is a consonant") }
    if how == "apart" { cx.note("Apart means that no two of them are neighbours") }
    cx.note(say!("Without the wish there are {n}. Equal letters are not told apart", n = Expr::int(orders(&all))));
    told(cx, v)
}

// ---------- codes and numbers ----------
pub fn codes_with(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, all) = (whole(cx, &a[0], 1, 1000, "How many places the code has")?, whole(cx, &a[1], 1, 1_000_000, "How many signs there are")?);
    let some = whole(cx, &a[2], 1, all, "How many of the signs are of the wanted sort")?;
    let (whole_, none) = (int(all).pow(n as u64), int(all - some).pow(n as u64));
    let v = &whole_ - &none;
    cx.step("MultiplyChoices", text(format!("all codes: {all}^{n}")), Expr::int(whole_));
    cx.step("MultiplyChoices", text(format!("those without any: {}^{n}", all - some)), Expr::int(none));
    cx.step("TheOthers", text(format!("{all}^{n} - {}^{n}", all - some)), Expr::int(v.clone()));
    if all == 36 { cx.note(say!("With 26 letters and 10 digits. If large and small letters are different signs, there are {n}", n = Expr::int(&int(62).pow(n as u64) - &int(62 - some).pow(n as u64)))) } else { cx.note(say!("There are {all} signs, and {some} of them are of the wanted sort", all, some)) }
    cx.note("The order counts, and the same sign may come again");
    told(cx, v)
}
pub fn numbers_with(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, d) = (whole(cx, &a[0], 1, 1000, "How many digits the numbers have")?, whole(cx, &a[1], 0, 9, "The digit")?);
    // The first digit is not 0, but the number 0 has one digit
    let all = if n == 1 { int(10) } else { &int(9) * &int(10).pow(n as u64 - 1) };
    let none = if n == 1 { int(9) } else { &int(if d == 0 { 9 } else { 8 }) * &int(9).pow(n as u64 - 1) };
    let v = &all - &none;
    cx.step("MultiplyChoices", text(format!("all numbers with {n} digits")), Expr::int(all));
    cx.step("MultiplyChoices", text(format!("those without a {d}")), Expr::int(none));
    cx.step("TheOthers", text(format!("with a {d} in at least one place")), Expr::int(v.clone()));
    if n == 1 { cx.note("0 counts as a number with one digit") } else { cx.note("No number begins with 0. A code may, so there are more codes than numbers") }
    told(cx, v)
}

/// 7s, 7's, sevens, the digit 7
pub fn read_digit(t: &str) -> Option<Expr> {
    const NAMES: [&str; 10] = ["zeros", "ones", "twos", "threes", "fours", "fives", "sixes", "sevens", "eights", "nines"];
    let t = fold(t.trim());
    let digit = |t: &str| t.parse::<i64>().ok().filter(|d| t.len() == 1 && *d >= 0);
    let d = NAMES.iter().position(|n| *n == t).map(|k| k as i64).or_else(|| digit(t.strip_prefix("the digit ").or_else(|| t.strip_prefix("digit "))?)).or_else(|| digit(t.strip_suffix("'s").or_else(|| t.strip_suffix("’s")).or_else(|| t.strip_suffix('s'))?));
    d.map(Expr::from)
}
/// How often a digit is written in 1, 2, ..., n: place by place.
pub fn written(n: i64, d: i64) -> i64 {
    let (mut all, mut p) = (0, 1i64);
    while p <= n {
        let (high, here, low) = (n / p / 10, n / p % 10, n % p);
        // A number does not begin with 0
        let high = if d == 0 { high - 1 } else { high };
        if d > 0 || high >= 0 { all += high * p + if here > d { p } else if here == d { low + 1 } else { 0 } }
        p *= 10;
    }
    all
}
pub fn digit_written(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, hi, lo) = (whole(cx, &a[0], 0, 9, "The digit")?, whole(cx, &a[1], 1, 1_000_000_000_000_000, "The last number")?, whole(cx, &a[2], 1, 1_000_000_000_000_000, "The first number")?);
    if lo > hi { return cx.refuse(No::Input, "The first number has to be the smaller one") }
    cx.spend(200)?;
    cx.note(say!("Every place counts: a number with two {d}s in it counts twice", d));
    told(cx, int(written(hi, d) - written(lo - 1, d)))
}

// ---------- a round table, teams, matches ----------
pub fn round_together(cx: &mut Cx, a: &[Expr]) -> R {
    let n = whole(cx, &a[0], 2, 5000, "How many people there are")?;
    let k = whole(cx, &a[1], 1, n, "How many sit together")?;
    cx.spend(n as u64 * 100)?;
    let v = if k == n { factorial(n - 1) } else { &factorial(n - k) * &factorial(k) };
    if k < n {
        cx.step("OneBlock", text(format!("the others beside the block: {}!", n - k)), Expr::int(factorial(n - k)));
        cx.step("InsideTheBlock", text(format!("{k}!")), Expr::int(factorial(k)));
    }
    cx.note(say!("Turning the whole round does not count as another way. Without the wish there are {all}", all = Expr::int(factorial(n - 1))));
    told(cx, v)
}
pub fn round_apart(cx: &mut Cx, a: &[Expr]) -> R {
    let n = whole(cx, &a[0], 2, 5000, "How many people there are")?;
    let k = whole(cx, &a[1], 1, n, "How many sit apart")?;
    cx.spend(n as u64 * 100)?;
    let m = n - k;
    let v = if m == 0 { Int::ZERO } else { &factorial(m - 1) * &crate::ways::falling(m, k) };
    if m > 0 {
        cx.step("FixOne", text(format!("the others round the table: ({m} - 1)!")), Expr::int(factorial(m - 1)));
        cx.step("IntoTheGaps", text(format!("{m} gaps for {k}")), Expr::int(crate::ways::falling(m, k)));
    }
    cx.note(say!("Turning the whole round does not count as another way. Without the wish there are {all}", all = Expr::int(factorial(n - 1))));
    told(cx, v)
}
pub fn with_leader(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, k) = (whole(cx, &a[0], 1, 1_000_000, "How many there are")?, whole(cx, &a[1], 1, 1000, "How many are chosen")?);
    let c = choose(n, k);
    cx.step("EachGroup", text(format!("the group: C({n}, {k})")), Expr::int(c.clone()));
    cx.step("MultiplyChoices", text(format!("one of the {k} leads it: × {k}")), Expr::int(&c * &int(k)));
    cx.note("The one who leads is one of those chosen");
    told(cx, &c * &int(k))
}
pub fn with_must(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, k) = (whole(cx, &a[0], 0, 100_000, "How many there are")?, whole(cx, &a[1], 0, 5000, "How many are taken")?);
    let must = whole(cx, &a[2], 0, n, "How many have to be among them")?;
    cx.spend(k as u64 * 100)?;
    let v = choose(n - must, k - must);
    cx.step("GiveFirst", text(format!("{must} are taken in any case")), text(format!("{} more from {}", (k - must).max(0), n - must)));
    cx.note(say!("The order does not matter. Without the wish there are {all}", all = Expr::int(choose(n, k))));
    told(cx, v)
}
pub fn not_both(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, k) = (whole(cx, &a[0], 2, 100_000, "How many there are")?, whole(cx, &a[1], 0, 5000, "How many are taken")?);
    cx.spend(k as u64 * 200)?;
    let (all, both) = (choose(n, k), choose(n - 2, k - 2));
    let v = &all - &both;
    cx.step("OrderIgnored", text(format!("all choices: C({n}, {k})")), Expr::int(all));
    cx.step("GiveFirst", text(format!("both are taken: C({}, {})", n - 2, k - 2)), Expr::int(both));
    cx.step("TheOthers", text("not both of them".into()), Expr::int(v.clone()));
    cx.note("One of the two may be chosen, or none of them. The order does not matter");
    told(cx, v)
}
// ---------- the sentences ----------
fn call(h: &str, a: &[i64]) -> Expr {
    Expr::call(h, a.iter().map(|n| Expr::from(*n)).collect())
}
fn all_in(all: &str, w: &[&str]) -> bool {
    w.iter().all(|w| all.split('|').any(|x| x == *w))
}
const NEAR: [&str; 8] = ["next to each other", "side by side", "together", "adjacent", "beside each other", "in one block", "neighbours", "neighbors"];
/// The text without one of the ends that say "next to each other".
fn near<'a>(w: &'a [&'a str]) -> Option<&'a [&'a str]> {
    NEAR.iter().find_map(|n| { let n: Vec<&str> = n.split(' ').collect(); w.ends_with(&n).then(|| &w[..w.len() - n.len()]) })
}
pub fn sentence(t: &str) -> Option<Expr> {
    if t.starts_with('-') || t.contains(" -") { return None }
    let raw: Vec<String> = t.trim().trim_end_matches(['?', '.', '!']).replace(['\'', '’'], "").split(|c: char| c.is_whitespace() || matches!(c, ',' | '-' | '"' | '“' | '”')).filter(|w| !w.is_empty()).map(String::from).collect();
    let low: Vec<String> = raw.iter().map(|w| fold(w)).collect();
    let w: Vec<&str> = low.iter().map(String::as_str).collect();
    of_letters(&w, &raw).or_else(|| of_codes(&w)).or_else(|| of_choices(&w))
}
/// "how many ways can you arrange the letters in BANANA so that no two As are next to each other".
fn of_letters(w: &[&str], raw: &[String]) -> Option<Expr> {
    let k = (1..w.len()).rev().find(|k| match w[*k - 1] { "word" => true, "of" | "in" | "from" => *k > 1 && matches!(w[*k - 2], "letters" | "arrangements" | "permutations" | "anagrams"), _ => false } && !matches!(w[*k], "the" | "a" | "which" | "that" | "letters"))?;
    let (head, word, tail) = (&w[..k], &raw[k], &w[k + 1..]);
    if !word.chars().all(char::is_alphabetic) || word.len() > 40 { return None }
    // In capitals it is the well-known sum. What the dictionary has is asked for in small letters
    if tail.is_empty() { return (word.chars().all(char::is_uppercase) && word.len() > 1 && all_in("how|many|different|distinct|words|arrangements|orders|can|be|made|formed|you|make|form|we|with|from|of|the|letters|word|all|using", head)).then(|| Expr::call("WordArrangements", vec![Expr::str(word.as_str())])) }
    // "5 letter arrangements of APPLE" uses all letters
    let n = word.chars().count() as i64;
    let head: Vec<&str> = (0..head.len()).filter(|k| !(number(head[*k]) == Some(n) && head.get(k + 1).is_some_and(|x| *x == "letter"))).map(|k| head[k]).collect();
    if !all_in("how|many|in|ways|way|can|you|we|i|arrange|rearrange|order|the|letters|letter|of|word|different|distinct|arrangements|permutations|anagrams|are|there|to|number|be|arranged|do|does|have|all", &head) { return None }
    let mut t = tail;
    while t.first().is_some_and(|x| all_in("be|arranged|rearranged|ordered|are|there|if|so|such|that|with|where|when|in|which|the|have|all", &[x])) { t = &t[1..] }
    let one = |x: &str| -> Option<String> { let c = x.chars().next()?; (x.chars().count() == 1 || x.len() == 2 && x.ends_with('s')).then(|| c.to_uppercase().collect()) };
    let group = |v: &[&str]| -> Option<String> { match v { ["vowels"] | ["the", "vowels"] => Some("vowels".into()), ["consonants"] | ["the", "consonants"] => Some("consonants".into()), [x] | ["letter", x] => one(x), _ => None } };
    let ends = |how: &str, v: &[&str]| { let v: Vec<&str> = v.iter().copied().filter(|x| !matches!(*x, "the" | "a" | "an" | "letter") || v.len() == 1).collect(); if let [x] = v[..] { one(x).map(|x| (how.to_string(), x)) } else { None } };
    let (how, who) = match t {
        ["start" | "starts" | "starting" | "begin" | "begins" | "beginning", "with", x @ ..] => ends("first", x)?,
        ["end" | "ends" | "ending", "with" | "in", x @ ..] => ends("last", x)?,
        ["no", "two", rest @ ..] => {
            let mut v = near(rest)?;
            while let [a @ .., "are" | "be" | "stand" | "stay" | "come" | "may" | "can" | "right"] = v { v = a }
            if v.first() == Some(&"of") { v = &v[1..] }
            match v { ["alike" | "identical" | "same" | "equal", "letters"] | ["letters", "alike"] => ("apart".into(), "alike".into()), v => ("apart".into(), group(v)?) }
        }
        rest => {
            let mut v = near(rest)?;
            while let [a @ .., "must" | "should" | "are" | "always" | "stay" | "stand" | "kept" | "remain" | "come" | "occur" | "be" | "all" | "to" | "have" | "appear" | "keep"] = v { v = a }
            ("together".into(), group(v)?)
        }
    };
    let name = if who.len() == 1 { who } else { who.to_lowercase() };
    Some(Expr::call("LetterWish", vec![Expr::str(word.as_str()), Expr::list(vec![Expr::str(how), Expr::str(name)])]))
}
/// "how many passwords of 8 characters with letters and digits at least one digit", "how many 3 digit numbers contain a 7".
fn of_codes(w: &[&str]) -> Option<Expr> {
    let w: Vec<&str> = w.iter().copied().filter(|x| !matches!(*x, "how" | "many" | "are" | "there" | "the" | "that" | "which" | "can" | "be" | "have" | "made" | "possible")).collect();
    if let [n, "digit", what, "contain" | "containing" | "with" | "contains", x @ ..] = &w[..] {
        let x = match x { [x @ .., "at", "least", "once"] => x, ["at", "least", "one", x @ ..] => x, x => x };
        let x = match x { ["a" | "an" | "digit", x] | ["a", "digit", x] | [x] => x, _ => return None };
        let (n, d) = (number(n)?, x.strip_suffix('s').unwrap_or(x).parse::<i64>().ok().filter(|d| (0..10).contains(d))?);
        return match *what { "numbers" | "integers" => Some(call("NumbersWithDigit", &[n, d])), "pins" | "codes" | "passcodes" => Some(call("CodesWithSome", &[n, 10, 1])), _ => None };
    }
    let [codes, "of" | "with", rest @ ..] = &w[..] else { return None };
    if !matches!(*codes, "passwords" | "codes" | "strings" | "passcodes") { return None }
    let rest = if let ["length", r @ ..] = rest { r } else { rest };
    let (n, rest) = match rest { [n, "characters" | "signs" | "symbols", r @ ..] => (number(n)?, r), [n, r @ ..] => (number(n)?, r), _ => return None };
    let at = rest.windows(3).position(|x| x == ["at", "least", "one"])?;
    let (from, [what]) = (&rest[..at], &rest[at + 3..]) else { return None };
    let from: Vec<&str> = from.iter().copied().filter(|x| !matches!(*x, "with" | "from" | "using" | "of" | "out" | "contain" | "containing" | "and" | "or" | "small" | "large")).collect();
    let all = match from[..] { ["letters", "digits"] | ["digits", "letters"] | ["letters", "numbers"] => 36, ["lowercase", "letters", "digits"] | ["uppercase", "letters", "digits"] => 36, _ => return None };
    Some(call("CodesWithSome", &[n, all, match *what { "digit" | "number" => 10, "letter" => 26, "vowel" => 5, _ => return None }]))
}
/// "how many ways to choose 3 people from 10 if John must be included", "... if two of them refuse to work together".
fn of_choices(w: &[&str]) -> Option<Expr> {
    // "a committee of 3 with a chairman from 10 people": one of the chosen is named besides
    if let Some(k) = (1..w.len().saturating_sub(1)).find(|k| w[*k - 1] == "with" && matches!(w[*k], "a" | "one") && matches!(w[*k + 1], "chairman" | "chair" | "chairperson" | "president" | "leader" | "captain")) {
        let e = crate::read::sentence(&[&w[..k - 1], &w[k + 2..]].concat().join(" ")).filter(|e| e.head_name() == Some("ChoiceCount"))?;
        return Some(Expr::call("ChoicesWithLeader", vec![e.at(0)?, e.at(1)?]));
    }
    let k = w.iter().rposition(|x| *x == "if" || *x == "but" || *x == "when")?;
    let e = crate::read::sentence(&w[..k].join(" ")).filter(|e| e.head_name() == Some("ChoiceCount"))?;
    let (n, size) = (e.at(0)?, e.at(1)?);
    const IN: &str = "must|has|have|to|be|included|chosen|picked|selected|on|in|part|of|the|team|committee|group|it|among|them|always";
    const NO: &str = "refuse|refuses|do|not|dont|will|wont|cannot|cant|want|to|work|serve|be|together|with|each|other|on|the|same|team|committee|both|chosen|get|along|people|of|them|play|in";
    let tail = &w[k + 1..];
    let name = |x: &str| x.chars().all(char::is_alphabetic) && x.len() > 1 && !all_in(IN, &[x]) && !all_in(NO, &[x]) && number(x).is_none() && !all_in("order|repetition|nobody|noone|everyone|everybody|all|neither|either|only|at|least|most|exactly|men|women|boys|girls|you|we|they|and|or", &[x]);
    let must = |v: &[&str]| (v.contains(&"must") || v.contains(&"has") || v.contains(&"have")) && v.iter().any(|x| matches!(*x, "included" | "chosen" | "picked" | "selected" | "team" | "committee" | "group" | "it")) && all_in(IN, v);
    let apart = |v: &[&str]| v.iter().any(|x| matches!(*x, "refuse" | "refuses" | "not" | "dont" | "wont" | "cannot" | "cant")) && v.iter().any(|x| matches!(*x, "together" | "both" | "along" | "other")) && all_in(NO, v);
    let two = match tail { ["two" | "2", v @ ..] => Some(v), [a, "and", b, v @ ..] if name(a) && name(b) && a != b => Some(v), _ => None };
    if two.is_some_and(apart) { return Some(Expr::call("ChoicesNotBoth", vec![n, size])) }
    let (many, v) = match tail { [a, "and", b, v @ ..] if name(a) && name(b) && a != b => (2, v), ["one" | "1", "of", "them", v @ ..] => (1, v), ["a", "certain" | "particular", "person" | "player" | "student", v @ ..] => (1, v), ["two" | "2", "of", "them", v @ ..] => (2, v), [a, v @ ..] if name(a) => (1, v), _ => return None };
    // "one of them must be chosen" is a certain one, but "if one is ..." is not read
    must(v).then(|| Expr::call("ChoicesWithMust", vec![n, size, Expr::from(many)]))
}
