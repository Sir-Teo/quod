//! What people type for a text, a word or a letter. A text belongs in quotes; without them only one word is taken, and
//! never where it could mean something else: "how many words are in Hamlet" is about a play.
use quod_expr::Expr;

const QUOTES: [(char, char); 5] = [('"', '"'), ('\u{201c}', '\u{201d}'), ('\'', '\''), ('\u{2018}', '\u{2019}'), ('\u{ab}', '\u{bb}')];
pub fn quoted(t: &str) -> Option<&str> {
    let t = t.trim();
    QUOTES.iter().find_map(|(a, b)| t.strip_prefix(*a)?.strip_suffix(*b))
}
/// Words of a question, and names of things that have letters, words or characters in another sense.
const NOT: &[&str] = &["a", "an", "the", "it", "this", "that", "them", "there", "each", "every", "all", "my", "your", "which", "what", "how", "word", "words", "name", "text", "sentence", "paragraph", "page", "book", "letter", "letters", "character", "characters",
    "alphabet", "alphabets", "language", "tweet", "english", "french", "german", "spanish", "italian", "latin", "greek", "russian", "hebrew", "arabic", "hawaiian", "chinese", "japanese", "korean", "welsh", "polish", "portuguese", "hindi", "bible", "quran", "scrabble", "wordle", "essay", "novel", "dictionary"];
/// One word of letters, also with a hyphen or an apostrophe inside.
fn one(t: &str) -> bool {
    let t = t.trim_end_matches(['.', '!', '?', ',']);
    t.chars().any(char::is_alphabetic) && !t.contains(|c: char| !(c.is_alphabetic() || c.is_numeric() || matches!(c, '-' | '\'' | '\u{2019}' | '\u{300}'..='\u{36f}' | '\u{200d}'))) && !NOT.contains(&t.to_lowercase().as_str())
}
/// A text in quotes, or a single word.
pub fn phrase(t: &str) -> Option<Expr> {
    quoted(t).map(Expr::str).or_else(|| Some(t.trim()).filter(|t| one(t)).map(Expr::str))
}
/// A word that is no unit and no short name of one: "how many m in a km" is not about letters.
pub fn long_word(t: &str) -> Option<Expr> {
    const UNITS: &[&str] = &["metre", "meter", "litre", "liter", "pound", "ounce", "gallon", "minute", "second", "tonne", "newton", "joule", "month", "century", "decade", "kilometre", "kilometer", "kilogram", "centimetre", "centimeter", "millimetre", "millimeter", "millilitre", "milliliter", "fortnight", "furlong", "fathom", "stone", "carat", "grain", "quart", "teaspoon", "tablespoon", "kilowatt", "megawatt", "calorie"];
    let word = |w: &&str| one(w) && w.chars().count() > 4 && !UNITS.contains(&w.to_lowercase().trim_end_matches('s'));
    quoted(t).map(Expr::str).or_else(|| Some(t.trim()).filter(word).map(Expr::str))
}
/// "the word hello", "my name Anna": the text itself, without what it is called.
fn bare_text(t: &str) -> &str {
    let t = t.trim();
    let low = t.to_ascii_lowercase();
    let at = |p: &&str| low.strip_prefix("the ").or(low.strip_prefix("my ")).unwrap_or(&low).strip_prefix(*p).map(|r| t.len() - r.len());
    ["word ", "name ", "phrase ", "sentence ", "string ", "text ", "message ", "following text "].iter().find_map(at).map_or(t, |k| t[k..].trim())
}
/// Any text, where the answer shows how it was taken: "reverse hello world". No formulas, lists or numbers, and nothing
/// that goes on with the question, such as "reverse the order of".
pub fn free(t: &str) -> Option<Expr> {
    let t = bare_text(t);
    let first = t.split(' ').next().unwrap_or("").to_lowercase();
    if quoted(t).is_none() && (t.contains(|c: char| c.is_ascii_digit()) || matches!(first.as_str(), "of" | "order" | "words" | "letters" | "digits" | "number" | "numbers" | "list" | "sort" | "every" | "all" | "each")) {
        return None;
    }
    quoted(t).map(Expr::str).or_else(|| (t.chars().any(char::is_alphabetic) && !t.contains(['{', '}', '[', ']', '=', '"', '\u{201c}', '\u{201d}', '^']) && !NOT.contains(&t.to_lowercase().as_str()) && !pointing(t)).then(|| Expr::str(t)))
}
/// "the word", "this sentence" and "my name" speak of a text, and "the quick fox" is one.
fn pointing(t: &str) -> bool {
    let low = t.to_lowercase();
    let mut w = low.split_whitespace();
    let (first, second) = (w.next().unwrap_or(""), w.next().unwrap_or(""));
    matches!(first, "a" | "this" | "my") || first == "the" && (w.next().is_none() || ["word", "name", "phrase", "sentence", "text", "string", "following", "letter", "alphabet", "number", "digit", "order", "list", "first", "last", "line", "title"].iter().any(|n| second.starts_with(n)))
}
/// A text that is to be written in a code. Digits belong to it, but nothing that is a number, and no question about the code.
pub fn message(t: &str) -> Option<Expr> {
    const NO: &[&str] = &["code", "codes", "simulate", "draw", "show", "explain", "find", "compute", "solve", "prove", "plot", "does", "which", "where", "color", "colors", "colour", "colours", "flag", "of", "cipher", "table", "translator", "how", "what", "why", "when", "who", "is", "count", "counting", "convert", "add", "multiply", "minus", "negative", "pi", "half", "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety", "hundred", "thousand", "million", "billion"];
    let t = bare_text(t);
    if quoted(t).is_some() { return quoted(t).filter(|q| !q.trim().is_empty() && crate::code::signals(t).is_none()).map(Expr::str) }
    let low = t.to_lowercase();
    let first = low.split([' ', '-']).next().unwrap_or("");
    let plain = |c: char| c.is_alphanumeric() || " ,.!?'\u{2019}-:;@&\u{300}".contains(c);
    (t.chars().any(char::is_alphabetic) && !t.starts_with(|c: char| c.is_ascii_digit()) && t.chars().all(plain) && !asked(&low) && !NO.contains(&first) && ![" hex", " hexadecimal", " octal", " decimal"].iter().any(|b| low.ends_with(b)) && !NOT.contains(&low.as_str())).then(|| Expr::str(t))
}
/// "write 2027 in binary and" is a piece of the question and no message: a joining word stands at its end, another code is named
/// in it, or behind a word such as "write" there are only numbers.
fn asked(low: &str) -> bool {
    const CODES: &[&str] = &["binary", "hex", "hexadecimal", "octal", "decimal", "morse", "braille", "ascii", "unicode", "base", "semaphore", "rot13", "base64", "a1z26"];
    const ORDERS: &[&str] = &["write", "give", "put", "express", "represent", "say", "print", "display", "translate", "encode", "turn", "change", "rewrite", "state", "please", "also", "then", "and", "tell", "me"];
    let w: Vec<&str> = low.split(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | ':')).filter(|w| !w.is_empty()).collect();
    let small = |w: &str| matches!(w, "the" | "number" | "numbers" | "as" | "a" | "an" | "decimal" | "integer" | "value") || ORDERS.contains(&w);
    w.last().is_some_and(|l| matches!(*l, "and" | "or" | "in" | "to" | "as" | "both" | "into" | "then"))
        || w.windows(2).any(|p| matches!(p[0], "in" | "to" | "into" | "as") && CODES.contains(&p[1]))
        || w.first().is_some_and(|f| matches!(*f, "and" | "or"))
        || w.first().is_some_and(|f| small(f)) && w.iter().any(|w| w.starts_with(|c: char| c.is_ascii_digit())) && w.iter().all(|w| small(w) || w.chars().all(|c| !c.is_alphabetic()))
}
/// What is looked for in a text or taken out of it: a letter, a word, or anything in quotes.
pub fn piece(t: &str) -> Option<Expr> {
    let t = t.trim();
    let low = t.to_lowercase();
    if class(t).is_some() || low == "duplicates" { return None }
    let at = ["the letters ", "the letter ", "letters ", "letter ", "the word ", "word "].iter().find(|p| low.starts_with(**p)).map_or(0, |p| p.len());
    let t = &t[at..];
    let one = |t: &str| !t.is_empty() && t.chars().all(|c| c.is_alphanumeric() || matches!(c, '-' | '\'')) && t.chars().any(char::is_alphabetic);
    quoted(t).filter(|t| !t.is_empty()).or_else(|| Some(t).filter(|t| one(t))).map(Expr::str)
}
/// Kinds of signs that can be taken out of a text together.
pub const CLASSES: &[(&str, &[&str])] = &[("spaces", &["space", "blanks", "white space", "whitespace"]), ("vowels", &[]), ("consonants", &[]), ("punctuation", &["punctuation marks"]), ("digits", &["numbers"]), ("letters", &[])];
pub fn class(t: &str) -> Option<Expr> {
    let low = t.trim().to_lowercase();
    let low = low.strip_prefix("all ").unwrap_or(&low);
    let low = low.strip_prefix("the ").unwrap_or(low);
    CLASSES.iter().find(|c| c.0 == low || c.1.contains(&low)).map(|c| Expr::str(c.0))
}
/// A text in quotes. Without them it is kept as a list of one text, so that the answer can say what is missing.
pub fn passage(t: &str) -> Option<Expr> {
    let t = t.trim();
    let named = ["the word ", "the name ", "the phrase ", "the sentence ", "the text ", "the string ", "the following text "].iter().any(|p| t.to_lowercase().starts_with(p));
    quoted(t).map(Expr::str).or_else(|| (t.chars().any(char::is_alphabetic) && !named && !t.contains(['"', '\u{201c}', '\u{201d}', '{', '['])).then(|| Expr::list(vec![Expr::str(t)])))
}
pub fn unquoted(e: &Expr) -> Option<&str> {
    e.args_of("List").filter(|a| a.len() == 1)?[0].as_str()
}
pub fn is_passage(e: &Expr) -> bool {
    e.as_str().is_some() || unquoted(e).is_some()
}
/// `r's`, `Rs`, `"r"`: a letter that somebody wants to count. `r` alone is not enough, it may be a unit.
pub fn letter(t: &str) -> Option<Expr> {
    let t = t.trim();
    let bare = quoted(t).or_else(|| ["'s", "\u{2019}s", "\u{2018}s"].iter().find_map(|s| t.strip_suffix(s)).or(t.strip_suffix('s').filter(|c| c.chars().all(char::is_uppercase))).and_then(|b| quoted(b).or(Some(b))))?;
    alone(bare)
}
pub fn alone(t: &str) -> Option<Expr> {
    let t = quoted(t).unwrap_or(t.trim());
    (crate::signs::signs(t).len() == 1 && t.chars().next().is_some_and(char::is_alphabetic)).then(|| Expr::str(t))
}
/// `r`, and `rs` for several of them, where a word follows that is no unit.
pub fn bare(t: &str) -> Option<Expr> {
    let t = t.trim();
    if quoted(t).is_some() { None } else { alone(t).or_else(|| alone(t.strip_suffix('s')?)) }
}
/// A single word, the name of a language too, or a text in quotes.
pub fn word_or_passage(t: &str) -> Option<Expr> {
    phrase(t).or_else(|| crate::change::language(t).map(|_| Expr::str(t.trim()))).or_else(|| passage(t))
}
pub fn is_letter(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| crate::signs::signs(t).len() == 1)
}
/// A word, a text in quotes, or a list in braces.
pub fn row(t: &str) -> Option<Expr> {
    if t.trim().starts_with('{') { quod_expr::parse(t).ok().filter(Expr::is_list) } else { phrase(t) }
}
