//! Words by their letters: crossword gaps, beginnings and endings, anagrams, words out of a handful of letters.
use crate::data::{cite_list, list, Entry};
use crate::dict::{grid, read_tongue, read_word, row};
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;

const NUMBERS: [&str; 15] = ["one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen"];
const PLACES: [&str; 10] = ["first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth"];
/// The conditions that a search can have.
const KEYS: [&str; 13] = ["length", "least", "most", "pattern", "starts", "ends", "contains", "letters", "without", "only", "not starts", "not ends", "not contains"];

fn rule(k: &str, v: impl Into<Expr>) -> Expr {
    Expr::call("Rule", vec![Expr::str(k), v.into()])
}
fn small(t: &str) -> bool {
    !t.is_empty() && t.len() < 30 && t.bytes().all(|c| c.is_ascii_lowercase())
}
/// One piece of a word, or several of which one has to be there: `a|b`.
fn pieces(t: &str) -> bool {
    t.split('|').all(small)
}
fn number(t: &str) -> Option<i64> {
    t.parse().ok().or_else(|| NUMBERS.iter().position(|n| *n == t).map(|k| k as i64 + 1)).filter(|n| (1..40).contains(n))
}
/// `c_t__h`, `c?t??h`, `c.t..h`: a gap for one letter; `*` for any number of them.
fn pattern(t: &str) -> Option<String> {
    let p: String = t.chars().map(|c| if matches!(c, '?' | '.' | '-') { '_' } else { c }).collect();
    (p.len() > 1 && p.len() < 40 && p.contains('_') && p.bytes().any(|c| c.is_ascii_lowercase()) && p.bytes().all(|c| c.is_ascii_lowercase() || matches!(c, b'_' | b'*'))).then_some(p)
}
/// `5 letter words starting with qu and ending in k`, `words with q and no u`, `c_t__h`: the list of conditions.
pub fn read_search(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches(['?', '!']).to_lowercase().replace([',', '"', '\u{201c}', '\u{201d}', ':', ';'], " ").replace("letters long", "letters").replace("-letter", " letter")
        .replace("don't ", "not ").replace("doesn't ", "not ").replace("n't ", " not ").replace("or more letters", "letters or more").replace("or fewer letters", "letters or fewer").replace("or less letters", "letters or fewer").replace("letters or less", "letters or fewer");
    if t.len() > 200 { return None }
    // Gaps may be typed with spaces between them: c _ t _ _ h
    let spaced = t.replace(' ', "");
    if t.contains('_') && t.split(' ').all(|w| w.len() < 3) {
        return pattern(&spaced).map(|p| Expr::list(vec![rule("pattern", Expr::str(p))]));
    }
    let mut w: Vec<&str> = t.split_whitespace().collect();
    // "5 letter word s _ a _ e"
    let gaps = w.iter().rposition(|x| x.len() > 1).map_or(0, |k| k + 1);
    let joined = w[gaps..].concat();
    if gaps > 0 && joined.contains(['_', '?']) && joined.len() > 1 { w.truncate(gaps); w.push(&joined) }
    let (mut v, mut k, mut words, mut mode): (Vec<Expr>, usize, bool, &str) = (vec![], 0, false, "");
    let mut have = String::new();
    let mut without = String::new();
    // "not ending in s", and how often "or" stands where nothing takes it
    let (mut not, mut middle) = (false, None);
    while k < w.len() {
        let at = |j: usize| w.get(k + j).copied().unwrap_or("");
        // "the third letter is r", "with r as the third letter"
        if let Some(n) = PLACES.iter().position(|p| *p == at(0)).filter(|_| at(1) == "letter") {
            let j = if matches!(at(2), "is" | "being" | "of") { 3 } else { 2 };
            if !(at(j).len() == 1 && small(at(j))) { return None }
            v.push(rule("pattern", Expr::str(format!("{}{}*", "_".repeat(n), at(j)))));
            (k, mode) = (k + j + 1, "");
            continue;
        }
        // "at least 8 letters", "fewer than 4 letters", "between 5 and 7 letters"
        let bound = [("at least", 0, true), ("no fewer than", 0, true), ("more than", 1, true), ("longer than", 1, true), ("over", 1, true), ("at most", 0, false), ("no more than", 0, false), ("up to", 0, false), ("fewer than", -1, false), ("less than", -1, false), ("shorter than", -1, false), ("under", -1, false)]
            .iter().find(|b| b.0.split(' ').enumerate().all(|(j, x)| at(j) == x)).map(|b| (b.0.split(' ').count(), b.1, b.2));
        if let Some((j, by, up)) = bound {
            v.push(rule(if up { "least" } else { "most" }, number(at(j))? + by));
            if !at(j + 1).starts_with("letter") { return None }
            (k, mode) = (k + j + 2, "");
            continue;
        }
        if let ("between" | "from", Some(a), "and" | "to", Some(b), true) = (at(0), number(at(1)), at(2), number(at(3)), at(4).starts_with("letter")) {
            v.extend([rule("least", a), rule("most", b)]);
            (k, mode) = (k + 5, "");
            continue;
        }
        // "a or b": the piece before it gets another one
        if at(0) == "or" {
            let next = if matches!(at(1), "a" | "an" | "the" | "with" | "in") && at(2).len() == 1 { 2 } else { 1 };
            let x = Some(at(next)).filter(|x| small(x) && !x.starts_with("start") && !x.starts_with("begin") && !x.starts_with("end") && !x.starts_with("contain") && !["words", "word", "not", "without", "no", "that"].contains(x))?;
            // "8 letters or more"
            if matches!(x, "more" | "fewer") {
                let last = v.pop()?;
                let [key, n] = last.args_of("Rule")? else { return None };
                if key.as_str() != Some("length") { return None }
                v.push(rule(if x == "more" { "least" } else { "most" }, n.as_i64()?));
                k += 2;
                continue;
            }
            if have.len() == 1 && v.is_empty() | (mode == "contains") {
                v.push(rule(if not { "not contains" } else { "contains" }, Expr::str(format!("{have}|{x}"))));
                have.clear();
            } else if mode == "without" && !without.is_empty() && x.len() == 1 {
                without.push_str(x);
            } else {
                let last = v.pop()?;
                let [key, old] = last.args_of("Rule")? else { return None };
                if !matches!(key.as_str(), Some("starts" | "ends" | "contains" | "not starts" | "not ends" | "not contains")) { return None }
                v.push(rule(key.as_str()?, Expr::str(format!("{}|{x}", old.as_str()?))));
            }
            k += next + 1;
            continue;
        }
        if (at(0), at(1), at(2)) == ("in", "the", "middle") {
            middle = Some(have.pop()?);
            (k, mode) = (k + 3, "");
            continue;
        }
        if at(0) == "all" && matches!((at(1), at(2)), ("vowels", _) | ("five" | "the", "vowels")) {
            have += "aeiou";
            k += if at(1) == "vowels" { 2 } else { 3 };
            continue;
        }
        match at(0) {
            "longest" | "shortest" | "commonest" => return None,
            "word" | "words" => words = true,
            // The words of that game have five letters
            "wordle" => { v.push(rule("length", 5)); words = true }
            "start" | "starts" | "starting" | "begin" | "begins" | "beginning" => { not = mode == "without"; mode = "starts" }
            "end" | "ends" | "ending" => { not = mode == "without"; mode = "ends" }
            "contain" | "contains" | "containing" | "include" | "includes" | "including" | "have" | "has" | "having" if mode == "without" => {}
            "contain" | "contains" | "containing" | "include" | "includes" | "including" | "have" | "has" | "having" | "with" if mode != "starts" && mode != "ends" || at(0) != "with" => mode = "contains",
            "without" | "no" | "not" | "excluding" | "but" | "lacking" => mode = if at(0) == "but" { "" } else { "without" },
            "vowels" | "vowel" if mode == "without" => without += "aeiou",
            "only" if at(1) == "the" || at(1) == "letters" || mode == "contains" => mode = "only",
            "letters" if mode == "contains" => mode = "letters",
            "that" | "which" | "the" | "all" | "an" | "in" | "it" | "and" | "english" | "are" | "is" | "for" | "of" | "list" | "letter" | "letters" | "do" | "find" | "with" | "me" | "give" | "show" | "some" | "there" | "any" | "crossword" | "clue" | "solver" | "matching" | "match" | "fit" | "fits" | "like" | "pattern" | "using" | "use" | "from" | "made" | "making" => {
                if matches!(at(0), "using" | "from") { mode = "only" }
            }
// "with a z in it" has an article, and "with a e i" three letters
            "a" if mode.is_empty() || at(1).len() == 1 && small(at(1)) && !(at(2).len() == 1 && small(at(2))) => {}
            x if number(x).is_some() && (at(1).starts_with("letter") || at(1) == "words") => {
                v.push(rule("length", number(x)?));
                words |= at(1) == "words";
                mode = "";
                k += 1;
            }
            // "two o's", "double e"
            "two" | "double" | "2" if matches!(at(1).trim_end_matches("'s").trim_end_matches("s"), l if l.len() == 1 && small(l)) => {
                let l = &at(1)[..1];
                if at(0) == "double" { v.push(rule("contains", Expr::str(l.repeat(2)))) } else { have.push_str(&l.repeat(2)) }
                k += 1;
            }
            x if pattern(x).is_some() => v.push(rule("pattern", Expr::str(pattern(x)?))),
            x if small(x) => match mode {
                "starts" | "ends" => { v.push(rule(&format!("{}{mode}", if not { "not " } else { "" }), Expr::str(x))); (mode, not) = ("", false) }
                // One letter after the other: with q and z; a longer piece stands together
                "contains" if x.len() == 1 => have.push_str(x),
                "contains" => v.push(rule("contains", Expr::str(x))),
                "letters" => have.push_str(x),
                "without" if x.len() == 1 => without.push_str(x),
                "without" => v.push(rule("not contains", Expr::str(x))),
                // The letters of one word, or letters one by one, and not "how many different"
                "only" if x.len() > 1 && v.iter().any(|r| r.args_of("Rule").is_some_and(|r| r[0].as_str() == Some("only"))) => return None,
                "only" => v.push(rule("only", Expr::str(x))),
                _ => return None,
            },
            _ => return None,
        }
        k += 1;
    }
    if !have.is_empty() { v.push(rule("letters", Expr::str(have))) }
    if !without.is_empty() { v.push(rule("without", Expr::str(without))) }
    // The middle of a word is a place only if its length is odd
    if let Some(c) = middle {
        let n = v.iter().filter_map(|r| r.args_of("Rule")).find(|r| r[0].as_str() == Some("length"))?[1].as_i64().filter(|n| n % 2 == 1)? as usize / 2;
        v.push(rule("pattern", Expr::str(format!("{0}{c}{0}", "_".repeat(n)))));
    }
    // Several pieces after "only": the letters one by one
    let only: String = v.iter().filter_map(|r| r.args_of("Rule").filter(|r| r[0].as_str() == Some("only"))?[1].as_str()).collect();
    if !only.is_empty() {
        v.retain(|r| r.args_of("Rule").is_some_and(|r| r[0].as_str() != Some("only")));
        v.push(rule("only", Expr::str(only)));
    }
    // "6 letter words from 4 letters" asks how many there can be
    if v.iter().filter(|r| r.args_of("Rule").is_some_and(|r| r[0].as_str() == Some("length"))).count() > 1 { return None }
    let gaps = v.iter().any(|r| r.args_of("Rule").is_some_and(|r| r[0].as_str() == Some("pattern")));
    Some(Expr::list(v)).filter(|e| (words || gaps) && is_search(e))
}
pub fn is_search(e: &Expr) -> bool {
    let one = |r: &Expr| r.args_of("Rule").is_some_and(|r| match (r[0].as_str(), r[1].as_str()) {
        (Some("length" | "least" | "most"), None) => r[1].as_i64().is_some_and(|n| (1..40).contains(&n)),
        (Some("pattern"), Some(p)) => pattern(p).is_some_and(|q| q == p),
        (Some("starts" | "ends" | "contains" | "not starts" | "not ends" | "not contains"), Some(p)) => pieces(p),
        (Some(k), Some(p)) => KEYS.contains(&k) && !matches!(k, "length" | "least" | "most") && small(p),
        _ => false,
    });
    e.is_list() && !e.args().is_empty() && e.args().len() < 12 && e.args().iter().all(one)
}
pub fn said_search(e: &Expr) -> String {
    let mut v = vec![];
    let mut n = String::new();
    for r in e.args().iter().filter_map(|r| r.args_of("Rule")) {
        let t = r[1].as_str().unwrap_or("");
        let any = t.replace('|', " or ");
        let each = || t.chars().map(String::from).collect::<Vec<_>>().join(", ");
        match r[0].as_str().unwrap_or("") {
            "length" => n = format!("{} letter ", r[1]),
            "pattern" => v.push(format!("like {t}")),
            "least" => v.push(format!("of at least {} letters", r[1])),
            "most" => v.push(format!("of at most {} letters", r[1])),
            "starts" => v.push(format!("starting with {any}")),
            "ends" => v.push(format!("ending in {any}")),
            "contains" => v.push(format!("containing {any}")),
            "not starts" => v.push(format!("not starting with {any}")),
            "not ends" => v.push(format!("not ending in {any}")),
            "not contains" => v.push(format!("not containing {any}")),
            "letters" => v.push(format!("with the letters {}", each())),
            "without" => v.push(format!("without {}", each())),
            _ => v.push(format!("using only {}", each())),
        }
    }
    format!("{n}words {}", v.join(" and "))
}
/// The question itself, for texts in which every word is part of the search.
pub fn question(t: &str) -> Option<Expr> {
    let low = t.trim().to_lowercase();
    if let Some(r) = ["how many words", "how many"].iter().find_map(|p| low.strip_prefix(p)) {
        return Some(Expr::call("CountWords", vec![read_search(&format!("words {}", r.replace("are there", "")))?]));
    }
    // What is a palindrome? It arrives as "a palindrome". Whatever no other entry has a phrase for, the dictionary may have.
    // A million is a number, and a minor scale is music
    let of = low.trim_start_matches("whats ").strip_prefix('a').and_then(|r| r.strip_prefix("n ").or(r.strip_prefix(' ')));
    if let Some(w) = of.map(|w| w.trim_end_matches(['?', ' '])).filter(|w| w.len() > 2 && w.split(' ').count() < 3 && !w.starts_with("word") && !w.ends_with("illion") && !w.ends_with(" file") && !matches!(*w, "hundred" | "thousand" | "dozen" | "googol") && !["minor", "major", "flat", "sharp"].iter().any(|m| w.starts_with(m))).and_then(read_word) { return Some(Expr::call("WordDefinition", vec![w, Expr::from(6)])) }
    // Stationary or stationery, the difference between affect and effect
    let two = low.trim_end_matches('?').trim();
    // Is receive or recieve correct
    let two = two.strip_prefix("is it ").or(two.strip_prefix("is ")).and_then(|r| r.strip_suffix(" correct").or(r.strip_suffix(" right"))).unwrap_or(two);
    let pair = ["difference between ", "differences between "].iter().find_map(|p| two.split_once(p)?.1.split_once(" and ")).or(two.split_once(" or "));
    let word = |w: &str| (w.len() > 2 && small(w) && !["true", "false", "yes", "heads", "tails", "odd", "even", "and", "not", "xor"].contains(&w)).then(|| Expr::str(w));
    if let Some((x, y)) = pair.and_then(|(x, y)| Some((word(x)?, word(y)?))) { return Some(Expr::call("WordChoice", vec![x, y])) }
    // Thank you in Japanese: there is nothing to answer it with, and it is no search
    if let Some((w, l)) = low.rsplit_once(" in ").and_then(|(w, l)| Some((read_word(w)?, read_tongue(l)?))) { return Some(Expr::call("WordTranslation", vec![w, l])) }
    read_search(t).map(|e| Expr::call("FindWords", vec![e, Expr::from(60)]))
}
pub fn is_question(e: &Expr) -> bool {
    matches!(e.head_name(), Some("FindWords" | "CountWords" | "WordDefinition" | "WordChoice" | "WordTranslation")) || e.args_of("Row").is_some_and(|a| a.len() == 2 && a[0].args().first().is_some_and(|w| w.as_str().is_some()))
}
fn fits(p: &[u8], w: &[u8]) -> bool {
    match (p.split_first(), w.split_first()) {
        (None, None) => true,
        (Some((b'*', rest)), _) => (0..=w.len()).any(|k| fits(rest, &w[k..])),
        (Some((c, p)), Some((x, w))) => (*c == b'_' || c == x) && fits(p, w),
        _ => false,
    }
}
fn counts(w: &str) -> [u8; 26] {
    let mut n = [0; 26];
    w.bytes().filter(u8::is_ascii_lowercase).for_each(|c| n[(c - b'a') as usize] += 1);
    n
}
/// Every word of the list that has all of it, the common ones first, and how many were left out because they can offend.
fn matching(cx: &mut Cx, e: &Expr) -> R<(Vec<Entry>, usize)> {
    if !is_search(e) { return cx.refuse(No::Input, "A search has conditions such as {\"length\" -> 5, \"starts\" -> \"qu\", \"ends\" -> \"k\", \"contains\" -> \"ee\", \"letters\" -> \"zx\", \"without\" -> \"u\", \"pattern\" -> \"c_t__h\", \"only\" -> \"abcde\"}") }
    let c: Vec<(&str, &Expr)> = e.args().iter().filter_map(|r| r.args_of("Rule")).filter_map(|r| Some((r[0].as_str()?, &r[1]))).collect();
    if c.iter().filter_map(|c| c.1.as_str()).any(|p| p.matches('*').count() > 3) { return cx.refuse(No::Unsupported, "At most three stars in a pattern") }
    cx.spend(20_000_000)?;
    // The list has every letter as a word, which nobody looks for
    let test = |w: &str| (w.len() > 1 || matches!(w, "a" | "i" | "o")) && c.iter().all(|(k, v)| {
        let t = v.as_str().unwrap_or("");
        match *k {
            "length" => v.as_i64() == Some(w.len() as i64),
            "pattern" => fits(t.as_bytes(), w.as_bytes()),
            "least" => v.as_i64().is_some_and(|n| w.len() as i64 >= n),
            "most" => v.as_i64().is_some_and(|n| w.len() as i64 <= n),
            "starts" | "not starts" => t.split('|').any(|t| w.starts_with(t)) != k.starts_with("not"),
            "ends" | "not ends" => t.split('|').any(|t| w.ends_with(t)) != k.starts_with("not"),
            "contains" | "not contains" => t.split('|').any(|t| w.contains(t)) != k.starts_with("not"),
            "letters" => { let (n, m) = (counts(w), counts(t)); (0..26).all(|k| n[k] >= m[k]) }
            "without" => !t.bytes().any(|c| w.as_bytes().contains(&c)),
            _ => w.bytes().all(|c| t.as_bytes().contains(&c)),
        }
    });
    let (rude, mut v): (Vec<Entry>, Vec<Entry>) = list(cx)?.iter().filter(|e| test(e.word)).partition(|e| e.rude);
    v.sort_by_key(|e| (e.rank, e.word));
    cite_list(cx);
    Ok((v, rude.len()))
}
pub fn find(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, rude) = matching(cx, &a[0])?;
    if v.is_empty() { return cx.refuse(No::Undefined, say!("The list has {n} words and their forms, and none of them fits. Names are not in it", n = Expr::from(list(cx)?.len() as i64))) }
    let most = a[1].as_i64().map_or(v.len(), |n| n.clamp(1, 200_000) as usize);
    if v.len() > most {
        cx.note(say!("{n} words of the list fit, and the {m} most common of them are shown. FindWords[..., All] gives all", n = Expr::from(v.len() as i64), m = Expr::from(most as i64)));
    } else if v.len() > 1 {
        cx.note(say!("{n} words of the list, the common ones first", n = Expr::from(v.len() as i64)));
    }
    if rude > 0 { cx.note("Words that can offend are left out") }
    Ok(Out::Done(row(&v.iter().take(most).map(|e| e.word).collect::<Vec<_>>())))
}
pub fn count(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, rude) = matching(cx, &a[0])?;
    cx.note(say!("Counted in one list of {n} words and their forms. Others are longer or shorter, and nobody knows how many words English has", n = Expr::from(list(cx)?.len() as i64)));
    if rude > 0 { cx.note("Words that can offend are counted as well") }
    Ok(Out::Done(Expr::from((v.len() + rude) as i64)))
}

// ---------- anagrams ----------

/// `tca`, `a t c r s`, `listen`, `qzaeio?`: letters in any order, `?` for any one.
pub fn read_letters(t: &str) -> Option<Expr> {
    let t: String = t.trim().trim_matches(['"', '\'']).to_lowercase();
    let v: Vec<&str> = t.split([' ', ',']).filter(|x| !x.is_empty() && *x != "and").collect();
    // Several words are no handful of letters
    if v.len() > 1 && v.iter().any(|x| x.len() > 1) { return None }
    Some(Expr::str(v.concat())).filter(is_letters)
}
pub fn is_letters(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| (2..=20).contains(&t.len()) && t.bytes().all(|c| c.is_ascii_lowercase() || c == b'?') && t.matches('?').count() < 3 && t.contains(|c| c != '?'))
}
/// Can the word be laid with these letters?
fn laid(w: &str, have: &[u8; 26], blank: u32) -> bool {
    let n = counts(w);
    (0..26).map(|k| n[k].saturating_sub(have[k]) as u32).sum::<u32>() <= blank
}
fn letters<'a>(cx: &Cx, e: &'a Expr) -> R<&'a str> {
    match e.as_str().filter(|_| is_letters(e)) { Some(t) => Ok(t), None => cx.refuse(No::Input, "This needs 2 to 20 letters from a to z, with ? for a letter that can be any") }
}
/// Every word with exactly these letters. Rare ones are only named beside the others.
fn full(cx: &mut Cx, t: &str, but: &str) -> R<Vec<&'static str>> {
    let (have, blank) = (counts(t), t.matches('?').count() as u32);
    cx.spend(8_000_000)?;
    let mut v: Vec<Entry> = list(cx)?.iter().filter(|e| !e.rude && e.word.len() == t.len() && laid(e.word, &have, blank)).collect();
    v.sort_by_key(|e| (e.rank, e.word));
    let (rare, usual): (Vec<Entry>, Vec<Entry>) = v.into_iter().filter(|e| e.word != but).partition(|e| e.rank > 6);
    let name = |v: Vec<Entry>| v.iter().map(|e| e.word).collect::<Vec<_>>();
    if usual.is_empty() { return Ok(name(rare)) }
    if !rare.is_empty() { cx.note(say!("Rare words that the list has as well: {w}", w = Expr::str(name(rare).join(", ")))) }
    Ok(name(usual))
}
pub fn anagrams(cx: &mut Cx, a: &[Expr]) -> R {
    let t = letters(cx, &a[0])?;
    let v = full(cx, t, t)?;
    cite_list(cx);
    if v.is_empty() { return cx.refuse(No::Undefined, say!("The list has no single word with exactly the letters of {t}. Quod does not look for anagrams of several words", t = Expr::str(t))) }
    Ok(Out::Done(row(&v)))
}
pub fn unscramble(cx: &mut Cx, a: &[Expr]) -> R {
    let t = letters(cx, &a[0])?;
    let v = full(cx, t, "")?;
    if v.is_empty() {
        cx.note("No word of the list uses all of these letters, so these are words with some of them");
        return from_letters(cx, a);
    }
    cite_list(cx);
    Ok(Out::Done(row(&v)))
}
/// The words of a row in the order of the alphabet, if there are enough of them to look through.
pub fn sorted(cx: &mut Cx, a: &[Expr]) -> R {
    let mut v: Vec<&str> = match a[0].args_of("Row") { Some([l, _]) => l.args().iter().filter_map(Expr::as_str).collect(), _ => vec![] };
    if v.len() < 6 { return cx.refuse(No::Input, "This puts six words or more in order, which stand in the row of another answer") }
    v.sort_by_key(|w| w.to_lowercase());
    Ok(Out::Done(row(&v)))
}
/// The values that stand on the English tiles.
const POINTS: [u8; 26] = [1, 3, 3, 2, 1, 4, 2, 4, 1, 8, 5, 1, 3, 1, 1, 3, 10, 1, 1, 1, 1, 4, 4, 8, 4, 10];
pub fn from_letters(cx: &mut Cx, a: &[Expr]) -> R {
    let t = letters(cx, &a[0])?;
    let (have, blank) = (counts(t), t.matches('?').count() as u32);
    cx.spend(20_000_000)?;
    let mut v: Vec<Entry> = list(cx)?.iter().filter(|e| !e.rude && e.word.len() > 1 && e.word.len() <= t.len() && laid(e.word, &have, blank)).collect();
    cite_list(cx);
    if v.is_empty() { return cx.refuse(No::Undefined, "No word of the list can be made of these letters") }
    // A blank tile counts nothing
    let points = |w: &str| { let (mut h, mut s) = (have, 0u32); for c in w.bytes() { let k = (c - b'a') as usize; if h[k] > 0 { h[k] -= 1; s += POINTS[k] as u32 } } s };
    v.sort_by_key(|e| (std::cmp::Reverse(e.word.len()), e.rank, e.word));
    let best = v.iter().map(|e| points(e.word)).max().unwrap_or(0);
    let top: Vec<&str> = v.iter().filter(|e| points(e.word) == best).map(|e| e.word).take(3).collect();
    cx.note(say!("{n} words of the list can be made. The most points by the values on English tiles: {w} with {p}. The lists that players use differ a little from this one", n = Expr::from(v.len() as i64), w = Expr::str(top.join(", ")), p = Expr::from(best as i64)));
    let mut rows = vec![];
    for n in (2..=t.len()).rev() {
        let of: Vec<&str> = v.iter().filter(|e| e.word.len() == n).map(|e| e.word).collect();
        if of.is_empty() || rows.len() > 5 { continue }
        let more = of.len().saturating_sub(24);
        rows.push(vec![format!("{n} letters"), of.iter().take(24).copied().collect::<Vec<_>>().join(", ") + &if more > 0 { format!(" and {more} more") } else { String::new() }]);
    }
    Ok(Out::Done(grid(rows)))
}
/// A word by chance, out of the common ones.
pub fn random(cx: &mut Cx, a: &[Expr]) -> R {
    let n = a[0].as_i64().unwrap_or(0);
    let v: Vec<&str> = list(cx)?.iter().filter(|e| !e.rude && e.rank < 3 && e.word.len() > 2 && (n == 0 || e.word.len() as i64 == n)).map(|e| e.word).collect();
    if v.is_empty() { return cx.refuse(No::Undefined, "The list has no common word of this length") }
    cite_list(cx);
    let k = cx.random("word")?.below(v.len() as u64) as usize;
    Ok(Out::Done(Expr::str(v[k])))
}
