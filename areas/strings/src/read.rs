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
/// Any text, where the answer shows how it was taken: "reverse hello world". No formulas, lists or numbers, and nothing
/// that goes on with the question, such as "reverse the order of".
pub fn free(t: &str) -> Option<Expr> {
    let t = t.trim();
    let first = t.split(' ').next().unwrap_or("").to_lowercase();
    if quoted(t).is_none() && (t.contains(|c: char| c.is_ascii_digit()) || matches!(first.as_str(), "of" | "order" | "words" | "letters" | "digits" | "list" | "sort" | "every" | "all" | "each")) {
        return None;
    }
    quoted(t).map(Expr::str).or_else(|| (t.chars().any(char::is_alphabetic) && !t.contains(['{', '}', '[', ']', '=', '"', '\u{201c}', '\u{201d}', '^']) && !NOT.contains(&t.to_lowercase().as_str()) && !["a ", "the ", "this ", "my "].iter().any(|p| t.to_lowercase().starts_with(p))).then(|| Expr::str(t)))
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
/// `pear, apple and fig` in quotes, or a list of texts in braces.
pub fn items(t: &str) -> Option<Expr> {
    let t = quoted(t).or_else(|| t.trim().strip_prefix('{')?.strip_suffix('}')).unwrap_or(t);
    if !t.contains(',') || t.contains(['[', '{', '=']) || !t.chars().any(char::is_alphabetic) {
        return None;
    }
    let t = t.replace(", and ", ", ").replace(" and ", ", ");
    let v: Vec<Expr> = t.split(',').map(|w| quoted(w).unwrap_or(w.trim())).filter(|w| !w.is_empty()).map(Expr::str).collect();
    let word = |e: &Expr| e.as_str().is_some_and(|t| t.contains(char::is_alphabetic) && !t.ends_with(" in") && !["sort ", "put ", "order ", "arrange ", "alphabetize "].iter().any(|p| t.to_lowercase().starts_with(p)));
    (v.len() > 1 && v.iter().all(word)).then(|| Expr::list(v))
}
pub fn is_items(e: &Expr) -> bool {
    e.is_list() && !e.is_empty() && e.args().iter().all(|x| x.as_str().is_some())
}
/// A word, a text in quotes, or a list in braces.
pub fn row(t: &str) -> Option<Expr> {
    if t.trim().starts_with('{') { quod_expr::parse(t).ok().filter(Expr::is_list) } else { phrase(t) }
}
