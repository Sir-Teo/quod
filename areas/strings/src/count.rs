//! Letters, words, sentences and syllables, and what follows from their numbers.
use crate::signs::signs;
use quod_area::{draw::Picture, say, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

pub fn text(t: impl Into<String>) -> R {
    Ok(Out::Done(Expr::str(t.into())))
}
pub fn whole(n: usize) -> R {
    Ok(Out::Done(Expr::from(n as i64)))
}
pub fn str(e: &Expr) -> &str {
    e.as_str().unwrap_or("")
}
/// The text of a passage. One without quotes could be a title, or end too early.
fn passage<'e>(cx: &Cx, e: &'e Expr) -> R<&'e str> {
    match crate::read::unquoted(e) {
        Some(t) => cx.refuse(No::Input, say!("Put the text itself in quotes, so that it is clear where it begins and ends: \"{t}\". The text of a book or a page that has this name is not known here", t = t.to_string())),
        None => Ok(str(e)),
    }
}
pub fn letter(s: &str) -> bool {
    s.chars().next().is_some_and(char::is_alphabetic)
}
pub fn vowel(s: &str) -> bool {
    crate::signs::plain(&s.to_lowercase()).0.starts_with(['a', 'e', 'i', 'o', 'u', 'æ', 'œ'])
}
/// Texts with letters outside of ASCII, of which some are several code points.
pub fn characters(cx: &mut Cx, a: &[Expr]) -> R {
    let t = passage(cx, &a[0])?;
    let v = signs(t);
    let blank = v.iter().filter(|s| s.trim().is_empty()).count();
    if blank > 0 {
        cx.note(say!("Without spaces it is {n}", n = (v.len() - blank) as i64));
    }
    if t.chars().count() != v.len() {
        cx.note(say!("What looks like one character is counted as one, such as a letter with its accent or a flag. In Unicode these are {n} code points", n = t.chars().count() as i64));
    }
    whole(v.len())
}
pub fn letters(cx: &mut Cx, a: &[Expr]) -> R {
    let t = passage(cx, &a[0])?;
    let v = signs(t);
    let n = v.iter().filter(|s| letter(s)).count();
    if n < v.len() {
        cx.note(say!("Only letters are counted. With spaces, digits and other signs it is {n}", n = v.len() as i64));
    }
    if let Some(k) = crate::change::size(t) {
        cx.note(say!("These are the letters of the word itself. The alphabet of this language has {k}", k = k as i64));
    }
    whole(n)
}
pub fn vowels(cx: &mut Cx, a: &[Expr]) -> R {
    let v: Vec<&str> = signs(str(&a[0])).into_iter().filter(|s| letter(s)).collect();
    if v.iter().any(|s| matches!(*s, "y" | "Y")) {
        cx.note("The vowels are a, e, i, o and u here. The letter y is counted as a consonant, though it often sounds like a vowel");
    }
    whole(v.iter().filter(|s| vowel(s)).count())
}
pub fn consonants(cx: &mut Cx, a: &[Expr]) -> R {
    let v: Vec<&str> = signs(str(&a[0])).into_iter().filter(|s| letter(s)).collect();
    if v.iter().any(|s| matches!(*s, "y" | "Y")) {
        cx.note("The letter y is counted as a consonant, though it often sounds like a vowel");
    }
    whole(v.iter().filter(|s| !vowel(s)).count())
}
/// How often one letter stands there, whatever its size.
pub fn letter_in(cx: &mut Cx, a: &[Expr]) -> R {
    let (l, v) = (str(&a[0]), signs(str(&a[1])));
    let low = l.to_lowercase();
    let at: Vec<usize> = (0..v.len()).filter(|k| v[*k].to_lowercase() == low).collect();
    if !at.is_empty() && at.len() <= 12 {
        cx.note(say!("At {places}, counted from the left", places = at.iter().map(|k| (k + 1).to_string()).collect::<Vec<_>>().join(", ")));
    }
    let large = at.iter().filter(|k| v[**k] == l.to_uppercase()).count();
    if large > 0 && large < at.len() {
        cx.note(say!("Capitals and small letters are counted together; {n} of them are capitals", n = large as i64));
    }
    let base = crate::signs::plain(&low).0;
    let more = v.iter().filter(|s| s.to_lowercase() != low && crate::signs::plain(&s.to_lowercase()).0 == base).count();
    if more > 0 {
        cx.note(say!("With another accent it occurs {n} times more, which are not counted", n = more as i64));
    }
    whole(at.len())
}
/// A part of a text: everywhere, and as a word of its own.
pub fn occurrences(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, t) = (str(&a[0]).to_lowercase(), passage(cx, &a[1])?.to_lowercase());
    let (want, mine): (Vec<&str>, Vec<&str>) = (signs(&p), signs(&t));
    cx.spend((want.len() * mine.len()) as u64)?;
    let (mut k, mut n) = (0, 0);
    while k + want.len() <= mine.len() {
        if mine[k..k + want.len()] == want[..] {
            n += 1;
            k += want.len();
        } else {
            k += 1;
        }
    }
    let own = words(&t).iter().filter(|w| **w == p).count();
    if own != n && want.len() > 1 && words(&p).len() == 1 {
        cx.note(say!("As a word of its own it occurs {n} times; the other times it is a part of a longer word", n = own as i64));
    }
    cx.note("Capitals and small letters count as the same");
    whole(n)
}
/// The most frequent first, and what is equally frequent in the order of the alphabet.
fn tally<'t>(v: impl Iterator<Item = &'t str>) -> Vec<(String, usize)> {
    let mut m = std::collections::BTreeMap::new();
    v.for_each(|s| *m.entry(s.to_string()).or_insert(0) += 1);
    let mut v: Vec<_> = m.into_iter().collect();
    v.sort_by_key(|r| std::cmp::Reverse(r.1));
    v
}
fn counted(cx: &mut Cx, v: Vec<(String, usize)>) -> R {
    if v.is_empty() {
        return cx.refuse(No::Input, "There is nothing in this text to count");
    }
    Ok(Out::Done(Expr::list(v.into_iter().map(|(s, n)| Expr::call("Rule", vec![Expr::str(s), Expr::from(n as i64)])).collect())))
}
pub fn letter_counts(cx: &mut Cx, a: &[Expr]) -> R {
    cx.note("Capitals and small letters are counted together");
    let low = passage(cx, &a[0])?.to_lowercase();
    counted(cx, tally(signs(&low).into_iter().filter(|s| letter(s))))
}
/// The most frequent letter, or all that share the first place.
pub fn most_letters(cx: &mut Cx, a: &[Expr]) -> R {
    let low = str(&a[0]).to_lowercase();
    let v = tally(signs(&low).into_iter().filter(|s| letter(s)));
    let Some(most) = v.first().map(|r| r.1) else { return cx.refuse(No::Input, "There are no letters in this text") };
    let top: Vec<&str> = v.iter().filter(|r| r.1 == most).map(|r| r.0.as_str()).collect();
    if most == 1 && top.len() > 1 {
        return cx.refuse(No::Undefined, "Every letter occurs just once, so none is the most common");
    }
    cx.note(if top.len() > 1 { say!("Each of them occurs {n} times", n = most as i64) } else { say!("It occurs {n} times", n = most as i64) });
    text(top.join(", "))
}
pub fn character_counts(cx: &mut Cx, a: &[Expr]) -> R {
    let t = passage(cx, &a[0])?;
    counted(cx, tally(signs(t).into_iter()))
}
pub fn word_counts(cx: &mut Cx, a: &[Expr]) -> R {
    cx.note("Capitals and small letters are counted together");
    let low = passage(cx, &a[0])?.to_lowercase();
    let w = words(&low);
    let Some(n) = a[1].as_i64().and_then(|n| usize::try_from(n).ok()).filter(|n| (1..=100).contains(n)) else { return cx.refuse(No::Input, "A run has between 1 and 100 words") };
    if n == 1 { return counted(cx, tally(w.into_iter())) }
    if w.len() < n { return cx.refuse(No::Input, say!("This text has only {k} words", k = w.len())) }
    // The first runs first where they come equally often
    let mut v: Vec<(&[&str], i64)> = vec![];
    cx.spend((w.len() * n) as u64)?;
    let mut at = std::collections::HashMap::new();
    for r in w.windows(n) { let k = *at.entry(r).or_insert_with(|| { v.push((r, 0)); v.len() - 1 }); v[k].1 += 1 }
    v.sort_by_key(|r| std::cmp::Reverse(r.1));
    Ok(Out::Done(Expr::list(v.into_iter().map(|(r, k)| Expr::call("Rule", vec![Expr::list(r.iter().map(|t| Expr::str(*t)).collect()), Expr::from(k)])).collect())))
}
/// The largest counts as bars.
pub fn bars(cx: &mut Cx, a: &[Expr]) -> R {
    let of = |r: &Expr| Some((r.args_of("Rule")?.first()?.as_str()?.to_string(), r.args().get(1)?.as_i64().filter(|n| (1..1_000_000_000).contains(n))?));
    let Some(v) = a[0].args().iter().map(of).collect::<Option<Vec<_>>>().filter(|v| v.len() > 1 && a[0].is_list()) else { return cx.refuse(No::Input, "Two or more counts are needed, for example {\"a\" -> 3, \"b\" -> 1}") };
    let show = &v[..v.len().min(12)];
    let (n, most) = (show.len() as f64, show.iter().map(|r| r.1).max().unwrap_or(1) as f64);
    let mut p = Picture::new([-3.0, 11.5], [-n - 0.2, 0.4]);
    for (k, (s, c)) in show.iter().enumerate() {
        let (y, w) = (-(k as f64), 10.0 * *c as f64 / most);
        let name = match s.as_str() { " " => "space".into(), "\n" => "new line".into(), s if signs(s).len() > 12 => signs(s)[..11].concat() + "\u{2026}", s => s.to_string() };
        p = p.area([[0.0, y - 0.85], [w, y - 0.85], [w, y - 0.15], [0.0, y - 0.15]], "series1").mark(&format!("bar{k}"), say!("{s} occurs {c} times", s = name.clone(), c = *c), None);
        p = p.text([-0.2, y - 0.5], name, "ink", -1).text([w + 0.2, y - 0.5], c.to_string(), "dim", 1);
    }
    let first = say!("Bars for how often each occurs; the longest is {s} with {c}", s = show[0].0.clone(), c = show[0].1);
    if v.len() > show.len() {
        cx.note(say!("The picture shows the {n} most frequent of {all}", n = show.len() as i64, all = v.len() as i64));
    }
    Ok(Out::Done(p.option("stretch", Expr::sym("True")).say(first).done()))
}

// ---------- words and sentences ----------
/// What stands between spaces and dashes and has a letter or digit in it, without the marks around it. "don't", "well-known" and "3.5" are one word each.
pub fn words(t: &str) -> Vec<&str> {
    t.split(|c: char| c.is_whitespace() || matches!(c, '\u{2013}' | '\u{2014}' | '/' | '\u{2026}')).flat_map(|w| w.split("--")).flat_map(|w| w.split("...")).map(|w| w.trim_matches(|c: char| !(c.is_alphanumeric() || ('\u{300}'..'\u{370}').contains(&c) || unspaced(c)))).filter(|w| w.contains(char::is_alphanumeric)).collect()
}
/// Scripts that write no spaces between words.
fn unspaced(c: char) -> bool {
    matches!(c, '\u{e00}'..='\u{eff}' | '\u{1000}'..='\u{109f}' | '\u{1780}'..='\u{17ff}' | '\u{3040}'..='\u{30ff}' | '\u{3400}'..='\u{9fff}' | '\u{20000}'..='\u{3ffff}')
}
fn spaced<'e>(cx: &Cx, e: &'e Expr) -> R<&'e str> {
    let t = passage(cx, e)?;
    if t.contains(unspaced) { cx.refuse(No::Unsupported, "This script writes no spaces between words, and a word list for it is not in the program") } else { Ok(t) }
}
/// Where a sentence ends: a full stop, a question or an exclamation mark, not behind an abbreviation, an initial or in a number.
pub fn sentences(t: &str) -> Vec<&str> {
    const SHORT: &[&str] = &["mr", "mrs", "ms", "dr", "prof", "st", "jr", "sr", "vs", "etc", "e.g", "i.e", "cf", "al", "fig", "no", "vol", "pp", "p", "ed", "eds", "approx", "dept", "est", "gen", "gov", "lt", "col", "sgt", "capt", "rev", "hon", "inc", "ltd", "co", "corp", "jan", "feb", "mar", "apr", "jun", "jul", "aug", "sep", "sept", "oct", "nov", "dec", "a.m", "p.m", "u.s", "u.k", "ph.d"];
    let (mut v, mut from) = (vec![], 0);
    let c: Vec<(usize, char)> = t.char_indices().collect();
    let mut k = 0;
    while k < c.len() {
        let mark = |c: char| matches!(c, '.' | '!' | '?' | '\u{2026}' | '\u{3002}' | '\u{ff01}' | '\u{ff1f}');
        if !mark(c[k].1) {
            k += 1;
            continue;
        }
        let start = k;
        while k < c.len() && (mark(c[k].1) || matches!(c[k].1, '"' | '\u{201d}' | '\'' | '\u{2019}' | ')' | ']')) { k += 1 }
        let asian = matches!(c[start].1, '\u{3002}' | '\u{ff01}' | '\u{ff1f}');
        let next = c[k..].iter().map(|c| c.1).find(|c| !c.is_whitespace());
        let apart = k == c.len() || c[k].1.is_whitespace() || asian;
        let last = t[from..c[start].0].rsplit(|c: char| c.is_whitespace() || c == '(').next().unwrap_or("").to_lowercase();
        let one = c[start].1 == '.' && k == start + 1;
        // "etc." and "p.m." can end a sentence: then a capital follows
        let end = matches!(last.as_str(), "etc" | "a.m" | "p.m" | "u.s" | "u.k" | "inc" | "ltd" | "co" | "jr" | "sr" | "ph.d" | "no") && next.is_some_and(char::is_uppercase);
        let short = one && (SHORT.contains(&last.as_str()) && !end || last.chars().count() == 1 && last.chars().all(char::is_alphabetic) && last != "i") && next.is_some();
        // "?" he asked: a small letter goes on with the sentence
        if apart && !short && !next.is_some_and(char::is_lowercase) {
            let to = c.get(k).map_or(t.len(), |c| c.0);
            v.push(t[from..to].trim());
            from = to;
        }
    }
    v.push(t[from..].trim());
    v.into_iter().filter(|s| s.contains(char::is_alphanumeric)).collect()
}
pub fn word_count(cx: &mut Cx, a: &[Expr]) -> R {
    let t = spaced(cx, &a[0])?;
    let v = words(t);
    if v.iter().any(|w| w.trim_matches('-').contains('-')) {
        cx.note("Words with a hyphen, such as well-known, count as one");
    }
    whole(v.len())
}
pub fn sentence_count(cx: &mut Cx, a: &[Expr]) -> R {
    whole(sentences(passage(cx, &a[0])?).len())
}
pub fn text_words(cx: &mut Cx, a: &[Expr]) -> R {
    Ok(Out::Done(Expr::list(words(spaced(cx, &a[0])?).into_iter().map(Expr::str).collect())))
}
pub fn text_sentences(cx: &mut Cx, a: &[Expr]) -> R {
    Ok(Out::Done(Expr::list(sentences(passage(cx, &a[0])?).into_iter().map(Expr::str).collect())))
}
pub fn longest(cx: &mut Cx, a: &[Expr]) -> R {
    let v = words(spaced(cx, &a[0])?);
    let long = |w: &str| signs(w).iter().filter(|s| letter(s)).count();
    let Some(n) = v.iter().map(|w| long(w)).max() else { return cx.refuse(No::Input, "There is no word in this text") };
    let mut all: Vec<&str> = vec![];
    v.into_iter().filter(|w| long(w) == n).for_each(|w| if !all.iter().any(|a| a.to_lowercase() == w.to_lowercase()) { all.push(w) });
    cx.note(say!("It has {n} letters", n = n as i64));
    if all.len() > 1 {
        cx.note(say!("Just as long: {others}", others = all[1..].join(", ")));
    }
    text(all[0])
}

// ---------- syllables and what is built on them ----------
/// Common words that the rules below get wrong, from the CMU Pronouncing Dictionary 0.7b, Copyright 1993-2015 Carnegie Mellon University.
const KNOWN: &str = "acre2 anyone3 barefoot2 baseball2 being2 bracelet2 business2 campfire3 carriage2 cashier2 cereal3 champion3 chocolate2 crooked2 desire3 diamond2 drawer1 elsewhere2 evening2 everybody4 everyday3 everything3 everywhere3 february4 fireworks2 forehead2 going2 \
gooseberry3 grapefruit2 homesick2 horseback2 horseshoe2 housewife2 housework2 hundred2 idea3 january4 joyous2 lawyer2 lion2 lonesome2 marriage2 maybe2 mayor2 nineteen2 ninety2 people2 pigeon2 poem2 policeman3 quiet2 radio3 rosebud2 royal2 safety2 seeing2 settlement3 \
sidewalk2 sideways2 soldier2 somebody3 somehow2 someone2 something2 sometime2 sometimes2 somewhere2 theater3 tire2 tired2 tongue1 vegetable3 wednesday2 wicked2";
/// Groups of vowels, without the silent endings of English, and with what is mostly spoken apart or together. Compared with the
/// CMU dictionary these rules are right for 94 of 100 longer words that they were not made from.
fn syllables_in(w: &str) -> usize {
    let w: String = crate::signs::plain(&w.to_lowercase()).0.chars().filter(|c| c.is_alphabetic()).collect();
    if let Some(n) = KNOWN.split(' ').find_map(|k| k.strip_prefix(w.as_str())?.parse().ok()) {
        return n;
    }
    let c: Vec<char> = w.chars().collect();
    let v = |c: char| matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y');
    // The consonant so many places from the end
    let at = |k: usize, but: &str| c.len().checked_sub(k).is_some_and(|k| !v(c[k]) && !but.contains(c[k]));
    let ends = |s: &str| w.ends_with(s);
    let mut n = (0..c.len()).filter(|k| v(c[*k]) && (*k == 0 || !v(c[*k - 1]))).count() as i64;
    // like, liked and likes, but not little, wanted and boxes
    let silent = if ends("e") {
        at(2, "") && !(ends("le") && at(3, "l"))
    } else if ends("ed") {
        at(3, "td") && !(ends("led") && at(4, "l"))
    } else {
        ends("es") && at(3, "scxzg") && !(ends("ches") || ends("shes") || ends("les") && at(4, "l"))
    };
    n -= silent as i64;
    let found = |l: &[&str]| l.iter().map(|p| w.match_indices(p).count() as i64).sum::<i64>();
    let last = |l: &[&str]| l.iter().filter(|p| ends(p)).count() as i64;
    n += found(&["yin", "ia", "yer", "eo", "tua", "rio", "auer", "bio"]) + last(&["ism", "ier", "iest"]) + w.starts_with("mc") as i64;
    n -= found(&["eness", "icall", "cial", "tial", "eful", "eless"]) + last(&["ely", "ement"]);
    n.max(1) as usize
}
/// Of a word, or of the parts of one with a hyphen.
fn syllables(w: &str) -> usize {
    w.split('-').filter(|p| p.contains(char::is_alphabetic)).map(syllables_in).sum::<usize>().max(1)
}
fn english(cx: &Cx, t: &str) -> R<()> {
    let other = |c: &char| c.is_alphabetic() && crate::signs::plain(&c.to_lowercase().to_string()).0.contains(|c: char| !(c.is_ascii() || "\u{e6}\u{153}\u{df}".contains(c)));
    if t.chars().any(|c| other(&c)) { cx.refuse(No::Unsupported, "This goes by the rules of English spelling, and the text is written in other letters") } else { Ok(()) }
}
pub fn syllable_count(cx: &mut Cx, a: &[Expr]) -> R {
    let t = passage(cx, &a[0])?;
    english(cx, t)?;
    let w = words(t);
    if w.is_empty() || w.iter().any(|w| w.contains(|c: char| c.is_ascii_digit())) {
        return cx.refuse(No::Input, "This needs words in letters; numbers are written out first, such as twenty-one");
    }
    cx.note("Estimated from the spelling by rules for English, which are right for about 9 of 10 words. Say the word slowly, or look it up, where it matters");
    if w.len() > 1 && w.len() < 40 {
        cx.note(say!("Word by word: {parts}", parts = w.iter().map(|w| format!("{w} {}", syllables(w))).collect::<Vec<_>>().join(", ")));
    }
    whole(w.iter().map(|w| syllables(w)).sum())
}
/// Words, sentences and syllables of English text.
fn sizes(cx: &mut Cx, e: &Expr) -> R<[Rat; 3]> {
    let t = passage(cx, e)?;
    english(cx, t)?;
    let (w, s) = (words(t), sentences(t).len() as i64);
    if w.is_empty() {
        return cx.refuse(No::Input, "There are no words in this text");
    }
    let y = w.iter().map(|w| syllables(w)).sum::<usize>() as i64;
    cx.note(say!("Words: {w}, sentences: {s}, syllables: {y}. The syllables are estimated from the spelling", w = w.len() as i64, s, y));
    if w.len() < 100 {
        cx.note("The formula was made for passages of 100 words or more; for a short text it says little");
    }
    Ok([w.len() as i64, s, y].map(Rat::from))
}
/// To so many parts of one.
fn near(r: Rat, parts: i64) -> Rat {
    Rat::from((r * Rat::from(parts) + Rat::frac(1, 2)).floor()) * Rat::frac(1, parts)
}
pub fn ease(cx: &mut Cx, a: &[Expr]) -> R {
    let [w, s, y] = sizes(cx, &a[0])?;
    let r = Rat::frac(206_835, 1000) - Rat::frac(1015, 1000) * &(&w / &s) - Rat::frac(846, 10) * &(&y / &w);
    let how = [(90, "very easy"), (80, "easy"), (70, "fairly easy"), (60, "plain English"), (50, "fairly difficult"), (30, "difficult")].iter().find(|h| r >= Rat::from(h.0)).map_or("very difficult", |h| h.1);
    cx.note(say!("On the scale of Flesch this is {how}. 60 to 70 is plain English, and more is easier", how));
    Ok(Out::Done(Expr::rat(near(r, 10))))
}
pub fn grade(cx: &mut Cx, a: &[Expr]) -> R {
    let [w, s, y] = sizes(cx, &a[0])?;
    cx.note("In years of school in the United States. A result below 0 means that the text is easier than the scale goes");
    Ok(Out::Done(Expr::rat(near(Rat::frac(39, 100) * &(&w / &s) + Rat::frac(118, 10) * &(&y / &w) - Rat::frac(1559, 100), 10))))
}
fn minutes(cx: &mut Cx, n: i64, speed: i64) -> R {
    let m = Rat::frac(n, speed);
    cx.note(say!("{n} words at {speed} words a minute", n, speed));
    let (v, unit) = if m < Rat::one() { (near(m * Rat::from(60), 1), "s") } else { (near(m, 10), "min") };
    Ok(Out::Done(Expr::call("Quantity", vec![Expr::rat(v), Expr::str(unit)])))
}
pub fn reading(cx: &mut Cx, a: &[Expr]) -> R {
    let n = words(spaced(cx, &a[0])?).len();
    minutes(cx, n as i64, 238)
}
fn some(cx: &Cx, e: &Expr) -> R<i64> {
    e.as_i64().filter(|n| (1..1_000_000_000).contains(n)).map_or_else(|| cx.refuse(No::Input, "This needs a number of words, from 1 on"), Ok)
}
pub fn reading_of(cx: &mut Cx, a: &[Expr]) -> R {
    let n = some(cx, &a[0])?;
    minutes(cx, n, 238)
}
pub fn speaking_of(cx: &mut Cx, a: &[Expr]) -> R {
    let n = some(cx, &a[0])?;
    minutes(cx, n, 150)
}
