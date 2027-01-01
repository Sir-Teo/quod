//! "In how many ways": whole sentences, read into calls of this area. Every word has to be used by what was understood or has
//! to be one that says nothing; otherwise the question is not read at all. So "3 people sit in a row if two are angry" is
//! never answered as if the last words were not there.
use crate::money;
use quod_area::fold;
use quod_expr::Expr;

const SMALL: [&str; 21] = ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen", "twenty"];
pub fn number(t: &str) -> Option<i64> {
    let t = t.trim();
    if t == "a" || t == "an" { return Some(1) }
    if t == "a hundred" { return Some(100) }
    let d = t.replace(',', "");
    if !d.is_empty() && d.len() < 16 && d.bytes().all(|b| b.is_ascii_digit()) && !t.starts_with(',') { return d.parse().ok() }
    SMALL.iter().position(|w| *w == t).map(|k| k as i64)
}
fn ints(v: &[i64]) -> Expr {
    Expr::ints(v.to_vec())
}
fn call(h: &str, a: &[i64]) -> Expr {
    Expr::call(h, a.iter().map(|n| Expr::from(*n)).collect())
}
fn lists(v: &[[i64; 2]]) -> Expr {
    Expr::list(v.iter().map(|p| ints(p)).collect())
}

/// The words of a question, and which of them have been understood.
#[derive(Clone)]
struct Q { w: Vec<String>, raw: Vec<String>, used: Vec<bool> }
/// Words that say nothing by themselves. No word that can change the number is among them: not, only, least, each, same.
const EMPTY: &str = "a|an|the|of|in|is|are|there|be|to|you|we|i|they|can|could|do|does|how|many|much|what|whats|ways|way|number|possible|total|different|for|if|and|find|calculate|count|have|has|on|at|by|with|who|that|which|my|our|their|it|will|would|from|out|out-of|show|me|please|exist|get|when|then|so|let|say|or|this|theres|as";
/// What may stand between a number and its noun without changing anything.
const PLAIN: &str = "different|distinct|new|small|single|various|separate|unique|distinguishable";
/// These are never the name of a thing: they mean something here.
const NO_NOUN: &str = "excluding|first|second|third|last|next|other|indistinguishable|different|once|either|all|than|cannot|adjacent|between|before|after|plus|minus|again|repeated|ways|such|where|that|probability|taken|how|many|what|when|among|into|couple|couples|families|family|twins|triplets|dozen|except|but|twice|thrice|double|half|few|fewer|less|every|per|about|together|apart|alike|not|no|never|or|and|more|at|least|most|exactly|only|if|with|without|from|of|out|in|to|by|times|each|same|identical|even|odd|distinct|repetition|but|is|are|can|both|x|must|digit|digits|letter|letters|neither|nor|choose|percent|dimensional|rolls|dice";
impl Q {
    fn new(t: &str) -> Q {
        let t = t.trim().trim_end_matches(['?', '.', '!']).replace(['’', '\''], "").replace("co-", "co").replace("vice-", "vice ");
        let mut raw: Vec<String> = vec![];
        for w in t.split(|c: char| c.is_whitespace() || matches!(c, '-' | '–' | ';' | ':' | '?' | '.' | '"' | '“' | '”')) {
            // A comma inside of 1,000 belongs to the number
            for (k, p) in w.split(',').enumerate() {
                if p.is_empty() { continue }
                let joins = k > 0 && p.len() == 3 && p.bytes().all(|b| b.is_ascii_digit()) && raw.last().is_some_and(|l| l.bytes().all(|b| b.is_ascii_digit())) && w.matches(',').count() == 1 && !t.contains(", ");
                match raw.last_mut() { Some(l) if joins => l.push_str(p), _ => raw.push(p.into()) }
            }
        }
        let w: Vec<String> = raw.iter().map(|x| fold(x)).collect();
        Q { used: vec![false; w.len()], w, raw }
    }
    /// The first place where one of these word groups stands unused.
    fn find(&self, all: &str) -> Option<(usize, usize)> {
        all.split('|').filter_map(|p| {
            let p: Vec<&str> = p.split(' ').collect();
            (0..=self.w.len().checked_sub(p.len())?).find(|k| p.iter().enumerate().all(|(j, x)| self.w[k + j] == *x && !self.used[k + j])).map(|k| (k, p.len()))
        }).min_by_key(|(k, n)| (*k, usize::MAX - n))
    }
    fn has(&self, all: &str) -> bool {
        self.find(all).is_some()
    }
    fn take(&mut self, all: &str) -> bool {
        let Some((k, n)) = self.find(all) else { return false };
        self.used[k..k + n].fill(true);
        true
    }
    /// All of them, wherever they stand.
    fn drop(&mut self, all: &str) {
        while self.take(all) {}
    }
    fn n(&self, k: usize) -> Option<i64> {
        self.w.get(k).filter(|w| *w != "a" && *w != "an").and_then(|w| number(w))
    }
    fn numbers(&self) -> Vec<usize> {
        (0..self.w.len()).filter(|k| !self.used[*k] && self.n(*k).is_some()).collect()
    }
    /// The number in this place, with the name of what is counted: "5 different books", "8 ice cream flavours".
    fn thing(&mut self, k: usize) -> (i64, String) {
        self.used[k] = true;
        let n = self.n(k).unwrap_or(0);
        let mut j = k + 1;
        while j < self.w.len() && !self.used[j] && in_list(PLAIN, &self.w[j]) { self.used[j] = true; j += 1 }
        // "3 of the boys"
        if self.w.get(j).is_some_and(|w| w == "of") && self.w.get(j + 1).is_some_and(|w| w == "the" || w == "them" || w == "these") { self.used[j] = true; self.used[j + 1] = true; j += 2; if self.w[j - 1] == "them" { return (n, String::new()) } }
        while j < self.w.len() && self.used[j] && in_list("identical|indistinguishable|equal|alike|distinct|distinguishable|same|different|labelled|labeled|unlabelled|unlabeled|indistinct|distinctive", &self.w[j]) { j += 1 }
        // "3 pairs of pants" are three to choose from
        if self.w.get(j).is_some_and(|w| w == "pairs") && self.w.get(j + 1).is_some_and(|w| w == "of") { self.used[j..j + 2].fill(true); j += 2 }
        let noun = |w: &str| w.chars().all(char::is_alphabetic) && w.len() > 2 && !in_list(NO_NOUN, w) && number(w).is_none();
        let Some(w) = self.w.get(j).filter(|w| !self.used[j] && noun(w)).cloned() else { return (n, String::new()) };
        self.used[j] = true;
        // "math books", "ice cream flavours": the second word is a plural and the first is not
        if !w.ends_with('s') && !in_list(PLURALS, &w) {
            if in_list(COLOURS, &w) && self.w.get(j + 1).is_some_and(|x| !self.used[j + 1] && noun(x) && !in_list(EMPTY, x)) { self.used[j + 1] = true; return (n, format!("{w} {}", self.w[j + 1])) }
            for more in 1..3 {
                let Some(last) = self.w.get(j + more).filter(|x| !self.used[j + more] && noun(x) && !in_list(EMPTY, x)) else { break };
                if last.ends_with('s') || in_list(PLURALS, last) { let last = last.clone(); self.used[j + 1..=j + more].fill(true); return (n, format!("{w} {last}")) }
            }
        }
        (n, w)
    }
    /// "Anna and Ben": two names that nobody has used yet.
    fn names(&mut self) -> bool {
        let name = |k: usize| !self.used[k] && self.raw[k].len() > 1 && self.raw[k].chars().next().is_some_and(char::is_uppercase) && self.raw[k].chars().skip(1).all(char::is_lowercase) && number(&self.w[k]).is_none();
        let Some(k) = (1..self.w.len().max(1) - 1).find(|k| self.w[*k] == "and" && name(k - 1) && name(k + 1)) else { return false };
        self.used[k - 1..=k + 1].fill(true);
        true
    }
    fn finished(&self) -> bool {
        self.w.iter().zip(&self.used).all(|(w, u)| *u || in_list(EMPTY, w))
    }
}
const COLOURS: &str = "red|blue|green|yellow|white|black|orange|purple|pink|brown|gray|grey|gold|silver";
const PLURALS: &str = "people|men|women|children|persons|fish|sheep|mice|dice|kids";
fn in_list(all: &str, w: &str) -> bool {
    all.split('|').any(|x| x == w)
}
/// "boys" and "boy", "women" and "woman", "math books" and "books".
fn same(a: &str, b: &str) -> bool {
    let one = |w: &str| { let w = w.rsplit(' ').next().unwrap_or(w); match w { "men" => "man".into(), "women" => "woman".into(), "children" => "child".into(), "people" => "person".into(), w => w.trim_end_matches('s').to_string() } };
    !a.is_empty() && one(a) == one(b)
}
/// Whoever says one of these does not want them together, wherever it stands in the sentence.
const NOT: &str = "no two|no 2|not|never|refuse|refuses|cannot|cant|wont|dont|do not|does not|doesnt|will not|separated|apart|avoid|hate|dislike|no longer|unwilling|isnt|arent|should not|shouldnt|mustnt|without";
const TOGETHER: &str = "next to each other|together|side by side|adjacent|beside each other|neighbours|neighbors|in one block|as a group";
const ORDER: &str = "order matters|the order matters|order counts|order is important|in order|ordered|where order matters";
const NO_ORDER: &str = "order does not matter|the order does not matter|order doesnt matter|order is not important|order not important|regardless of order|unordered|ignoring order|order ignored";
const AGAIN: &str = "with repetition|with replacement|repetition allowed|repetitions allowed|repetition is allowed|repetitions are allowed|repeats allowed|repeats are allowed|with repeats|can repeat|may repeat|can be repeated|may be repeated|can be used again|can be reused|with repetitions|digits can repeat|repeating allowed";
const ONCE: &str = "without repeated digits|without repeated letters|without repeated|without repetition|without repetitions|without repeating a digit|without repeating digits|without repeating any digit|without repeating any digits|without repeating a letter|without repeating letters|without repeating|without repeats|without replacement|no repetition|no repetitions|no repeats|no repeating|repetition not allowed|repetition is not allowed|repeats not allowed|repeats are not allowed|not repeated|cannot repeat|cant repeat|cannot be repeated|can not be repeated|may not repeat|no repeated|not repeating|used once|used only once|only once|at most once|all different|all distinct|different digits|distinct digits|different letters|distinct letters|no digit repeats|no digit twice|no digit is repeated|no letter repeats|different signs|different characters|no digits repeat|no two alike|no same";
impl Q {
    /// Takes a wish and the words behind it that only finish it: "without repetition of digits".
    fn wish(&mut self, all: &str, tail: &str) -> bool {
        let Some((k, n)) = self.find(all) else { return false };
        let end = (k + n..self.w.len()).find(|j| !in_list(tail, &self.w[*j])).unwrap_or(self.w.len());
        self.used[k..end].fill(true);
        true
    }
    fn again(&mut self) -> Option<bool> {
        const TAIL: &str = "of|digits|digit|letters|letter|numbers|signs|characters|are|is|allowed|each|in|them|it|can|be|used";
        if self.wish(ONCE, TAIL) { Some(false) } else if self.wish(AGAIN, TAIL) { Some(true) } else { None }
    }
}

type Intent = fn(&mut Q) -> Option<Expr>;
const INTENTS: &[Intent] = &[cards, games, birthdays, couples, sure, handshakes, stairs, steps_in_grid, tiles, own, chosen_with, posts, subsets, digit_numbers, codes, of_letters, alternate, blocks, side_by_side, round, in_teams, menu, shared, from_groups, chosen, in_a_row];
/// What every such question has. A text without one of these is not read, here as in the index: "draw 2 aces from 52 cards" asks for a chance.
pub const SIGNS: &str = "split&team|plate&letter|play&each other|birth&month|hands&card|letter words|anagram|combo|circular|round table|seating|team|jury|stack|pin|largest amount|cant|can't|paths|routes|neighbo|sock|secret santa|topping|envelope|order&hang|choose|combination|nobody gets|identical|hand out|distribute|password|catch|ncr|npr|ways|committee|topping|scoop|outfit|men&women|boys&girls|many&orders|handshake|shake hands|shook hands|clink|arrange|permutation|combinations|many&committee|many&team|many&group|many&password|many&code|many&plate|many&pin|many&digit&number|many&string|many&word|many&outfit|many&meal|many&menu|many&subset|many&path|many&route|sure|certain|guarantee|derangement|own |domino&tiling|dominoes";
pub fn sentence(t: &str) -> Option<Expr> {
    if !quod_area::signs::may(SIGNS, t, |_| false) { return None }
    if t.len() > 300 || !t.is_ascii() && t.chars().any(|c| c.is_control()) { return None }
    // "do not refuse", "never apart": what two of these mean together is not guessed
    if fold(t).split(|c: char| !c.is_alphanumeric() && c != '\'' && c != '’').filter(|w| in_list(NEGATIVE, &w.replace(['\'', '’'], ""))).count() > 1 { return None }
    if let Some(e) = change(t).or_else(|| points(t)).or_else(|| tasks(t)).or_else(|| crate::wishes::sentence(t)) { return Some(e) }
    let low = fold(t);
    let cards = ["a standard deck of 52 cards", "a deck of 52 cards", "a standard deck of cards", "a deck of cards", "a pack of cards", "a standard deck", "a deck"].iter().find(|w| low.contains(**w));
    let q = Q::new(&cards.map_or(t.into(), |w| low.replace(w, "52 cards")));
    // A chance is another question
    if q.w.len() > 45 || q.has("probability|chance|chances|odds|likely|likelihood|average|expected|long|cost|percent|years|minutes|hours|days") { return None }
    INTENTS.iter().find_map(|f| {
        let mut q = q.clone();
        f(&mut q).filter(|_| q.finished())
    })
}
const NEGATIVE: &str = "not|never|no|none|nobody|noone|cannot|cant|wont|dont|doesnt|isnt|arent|shouldnt|mustnt|refuse|refuses|avoid|avoiding|hate|hates|dislike|dislikes|unwilling|without|except|neither|only|apart|separated|wrong";
/// The heads of what is read here.
const HEADS: &[&str] = &["ArrangementCount", "AlikeArrangements", "OrderedChoices", "RoundTableSeatings", "WordArrangements", "TogetherArrangements", "ApartArrangements", "NotTogetherArrangements", "BlockArrangements", "AlternatingArrangements", "NobodyGetsOwn", "ChoiceCount", "ChoicesWithRepeats", "ScoopChoices", "SubsetCount", "GroupChoices", "ConditionedChoices", "OneOfEach", "TeamSplits", "EqualTeams", "CodeCount", "DigitNumbers", "HandshakeCount", "HandshakePeople", "ShareAlike", "ShareDifferent", "ShareWays", "SameBoxes", "DrawsToBeSure", "ChangeWays", "StairWays", "GridPaths", "GridWays", "DominoTilings", "TaskOrders", "LetterWish", "CodesWithSome", "NumbersWithDigit", "RoundTogether", "RoundApart", "ChoicesWithMust", "ChoicesNotBoth", "MatchCount"];
pub fn is_sentence(e: &Expr) -> bool {
    e.head_name().is_some_and(|h| HEADS.contains(&h))
}

// ---------- orders ----------
const VERBS: &str = "filled|seatings|stack|stacked|on top of each other|read|visit|watch|listen to|paint|answer|park|parked|seating|arrange|arranged|arranging|order|ordered|seat|seated|sit|sitting|stand|standing|line up|lined up|line|lined|queue|queue up|placed|place|put|rank|ranked|finish|sort|permute|take|occupy|fill|be|sequence|display|displayed|hang";
const PLACES: &str = "in a row|in a line|on a shelf|on the shelf|on a bookshelf|on a bench|in a queue|on a sofa|on a couch|in line|up|for a photo|for a photograph|for a picture|along a wall|on a wall|on the wall|on my wall|in sequence|around|next to one another|the race|a race|race|down";
const WHO: &str = "particular|certain|specific|given|people|persons|books|friends|must|always|have to|want to|wants to|need to|insist on|should|them|him|themselves|all|sit|stand|sitting|standing|seated|stay|kept|where|provided|so that|such that|while|these|those|couple|be|being|to|get along|like";
fn in_a_row(q: &mut Q) -> Option<Expr> {
    let verb = q.has("filled|occupied|stack|stacked|arrange|arranged|arranging|order|ordered|orders|seat|seated|sit|sitting|stand|standing|line up|lined up|queue|rank|ranked|finish|permute|arrangements|permutations|permutation|orderings|in a row|in a line|on a shelf|race");
    if !verb { return None }
    let of = |q: &Q| q.has("permutations of|permutation of");
    let all = q.numbers();
    let perms = of(q);
    let alike = coloured(q);
    let sits = q.w.windows(2).any(|w| in_list("chairs|seats|places|benches", &w[0]) && in_list("sit|stand|sitting|standing|seated", &w[1]));
    let joined = all.last().is_some_and(|k| *k > 0 && q.w[k - 1] == "and");
    q.drop("permutations|permutation|arrangements|orders|orderings|taken|all");
    if all.is_empty() || all.len() > 4 { return None }
    let v: Vec<(i64, String)> = all.iter().map(|k| q.thing(*k)).collect();
    q.drop(PLACES);
    q.drop(VERBS);
    q.drop(ORDER);
    q.drop("time|once|them|these|those");
    if alike { return Some(Expr::call("AlikeArrangements", vec![ints(&v.iter().map(|x| x.0).collect::<Vec<_>>())])).filter(|_| v.len() > 1 && joined && v.iter().all(|x| !x.1.is_empty())) }
    match &v[..] {
        [(n, _)] => Some(call("ArrangementCount", &[*n])),
        // Chairs do not sit on people
        _ if sits => None,
        // Seats and people: whichever is fewer is filled
        [(n, a), (m, b)] if [a, b].iter().any(|s| in_list("chairs|seats|places|chair|seat|spots|spot|positions|benches|spaces|slots|hooks", s.rsplit(' ').next().unwrap_or(""))) || perms || q.w.iter().any(|w| w == "time") || same(a, b) || b.is_empty() || a.is_empty() => Some(call("OrderedChoices", &[*n.max(m), *n.min(m)])),
        // Several sorts of people in one row are all different. "4 cars in 4 garages" are not 8 things
        v if v.iter().all(|x| !x.1.is_empty()) && joined => Some(call("ArrangementCount", &[v.iter().map(|x| x.0).sum()])),
        _ => None,
    }
}
fn round(q: &mut Q) -> Option<Expr> {
    if !q.take("around a round table|round a round table|at a round table|around a circular table|at a circular table|around a table|round a table|in a circle|in a ring|round table|circular table|around a campfire|round a campfire|circular arrangements|circular arrangement|circular permutations|around the table") { return None }
    // "if two refuse to sit next to each other", "if Tom and Ann sit together"
    let lone = q.take("no two|no 2");
    let apart = lone | q.take(NOT);
    q.drop(NOT);
    let wish = q.take(TOGETHER);
    q.drop(TOGETHER);
    let v: Vec<i64> = q.numbers().into_iter().map(|k| q.thing(k).0).collect();
    let couple = wish && v.len() == 1 && q.names();
    q.drop(VERBS);
    q.drop("arrangements|around");
    if !wish { return if let ([n], false) = (&v[..], apart) { Some(call("RoundTableSeatings", &[*n])) } else { None } }
    q.drop(WHO);
    q.drop(PLACES);
    let (n, k) = match v[..] { [n, k] if k > 0 && k <= n => (n, k), [n] if couple => (n, 2), _ => return None };
    if apart && k > 2 && !lone { return None }
    Some(call(if apart { "RoundApart" } else { "RoundTogether" }, &[n, k]))
}
/// Balls of one colour look alike, which people of one sort do not.
fn coloured(q: &Q) -> bool {
    (1..q.w.len()).any(|k| q.n(k - 1).is_some() && in_list(COLOURS, &q.w[k]))
}
/// "5 people in a row if 2 of them must sit together", "4 boys and 3 girls if the girls sit together".
fn side_by_side(q: &mut Q) -> Option<Expr> {
    if coloured(q) { return None }
    let lone = q.take("no two|no 2");
    let apart = lone | q.take(NOT);
    q.drop(NOT);
    if !q.take(TOGETHER) && !(apart && q.w.iter().any(|w| w == "apart" || w == "separated")) || q.has("table|circle|ring") { return None }
    q.drop(TOGETHER);
    let all = q.numbers();
    let v: Vec<(i64, String)> = all.iter().map(|k| q.thing(*k)).collect();
    let n: i64 = v.iter().map(|x| x.0).sum();
    let couple = v.len() == 1 && q.names();
    // The group that is meant is named once more without its number
    let named = (0..q.w.len()).find_map(|k| v.iter().position(|x| !q.used[k] && v.len() > 1 && same(&q.w[k], &x.1)).map(|j| (k, j)));
    let (n, k) = match (&v[..], named) {
        ([(n, _)], None) if couple && *n > 1 => (*n, 2),
        // "7 of them" are never all of them
        ([(n, a), (k, b)], None) if k < n && (!a.is_empty() || b.is_empty()) => (*n, *k),
        ([(m, _), (k, a), (j, b)], None) if j <= k && same(a, b) => (m + k, *j),
        ([(k, a), (m, _), (j, b)], None) if j <= k && same(a, b) => (m + k, *j),
        (v, Some((at, j))) if v.len() < 5 => { q.used[at] = true; (n, v[j].0) }
        _ => return None,
    };
    // "Not all of them together" is not "no two of them together"
    if apart && k > 2 && !lone && q.has("all") { return None }
    q.drop(WHO);
    q.drop(PLACES);
    q.drop(VERBS);
    Some(call(if !apart { "TogetherArrangements" } else if lone || k < 3 { "ApartArrangements" } else { "NotTogetherArrangements" }, &[n, k]))
}
/// "3 maths and 2 physics books if books of the same subject stay together", "boys together and girls together".
fn blocks(q: &mut Q) -> Option<Expr> {
    if coloured(q) { return None }
    if !q.take("books of the same subject|the same subject|same subject|each group|each kind|each sort|the same kind|same kind|each family|families|each type|each subject|same sex|the same sex") || !q.take(TOGETHER) || q.has("not|never|no") { return None }
    let v: Vec<i64> = q.numbers().into_iter().map(|k| q.thing(k).0).collect();
    if v.len() < 2 { return None }
    q.drop(WHO);
    q.drop(PLACES);
    q.drop(VERBS);
    Some(Expr::call("BlockArrangements", vec![ints(&v)]))
}
fn alternate(q: &mut Q) -> Option<Expr> {
    if coloured(q) { return None }
    if !q.take("alternate|alternating|alternately|by turns|in alternating order|taking turns") { return None }
    let [a, b] = q.numbers()[..] else { return None };
    let ((m, x), (n, y)) = (q.thing(a), q.thing(b));
    if x.is_empty() || same(&x, &y) { return None }
    for w in [&x, &y] { q.drop(w) }
    q.drop(PLACES);
    q.drop(VERBS);
    q.drop(WHO);
    Some(call("AlternatingArrangements", &[m, n]))
}
fn of_letters(q: &mut Q) -> Option<Expr> {
    let how = q.take("anagrams|arrangements|permutations|rearrangements|arranged|arrange|rearrange|rearranged|order|ordered|permute|orders|scramble|orderings");
    if !how { return None }
    let word = q.take("letters of the word|letters in the word|letters of|letters in|letters from|letters from the word|the letters of|word|the word");
    q.drop("the word|word|arrangements|permutations");
    if !q.numbers().is_empty() { return None }
    let left: Vec<usize> = (0..q.w.len()).filter(|k| !q.used[*k] && !in_list(EMPTY, &q.w[*k])).collect();
    let [k] = left[..] else { return None };
    let t = &q.raw[k];
    // Without "letters" or "word" only a word in capitals is one
    if !(word || t.len() > 1 && t.chars().all(|c| c.is_uppercase())) || !t.chars().all(char::is_alphabetic) { return None }
    q.used[k] = true;
    Some(Expr::call("WordArrangements", vec![Expr::str(t.as_str())]))
}
fn own(q: &mut Q) -> Option<Expr> {
    if !q.take("their own|her own|his own|his or her own|its own|own|themselves|wrong envelopes|the wrong envelopes|wrong envelope|the wrong envelope|derangements of|derangements|derangement|the right one|the right envelope") { return None }
    let [k] = q.numbers()[..] else { return None };
    let n = q.thing(k).0;
    q.drop("nobody|no one|noone|none|gets|get|draws|draw|takes|takes back|receives|person|everyone|all|go|goes|into|put|in|secret santa|name|names|hat|hats|coat|coats|gift|gifts|present|letter|letters|envelope|envelopes|right|one|the right one|the right|place|themselves|not|back|each|returned|return|ends up with|picks|items|things|elements|so that|where|person|exchange|exchange gifts");
    Some(call("NobodyGetsOwn", &[n]))
}

// ---------- choices ----------
const PARTS: &str = "combos|jury|number|teams|team|committees|committee|groups|group|combinations|permutations|selections|subsets|choices|sets|hands|crews|squads|panels|juries|size|triples|pairs";
const PICK: &str = "combos|combo|jury|choose|chosen|choosing|pick|picked|picking|select|selected|selecting|selection|selections|form|formed|forming|make|made|elect|elected|combinations|combination|committee|committees|team|teams|group|groups|subset|draw|drawn|create|created|build|jury|delegation|crew|squad|consisting|containing|made up|hire|invite|set up|assemble|panel";
fn chosen(q: &mut Q) -> Option<Expr> {
    let perm = q.take("permutations|permutation") || q.has(ORDER);
    if !perm && !q.has(PICK) && !q.has("toppings|scoops|scoop") { return None }
    let of_teams = q.take("scoops|scoop|toppings|topping|donuts|doughnuts|bagels|drinks|balloons|candies|sweets");
    let kind_again = of_teams;
    if of_teams { q.used.iter_mut().zip(&q.w).filter(|(_, w)| in_list("scoops|scoop|toppings|topping|donuts|doughnuts|bagels|drinks|balloons|candies|sweets", w)).for_each(|(u, _)| *u = false) }
    let again = q.again();
    let order = perm | q.take(ORDER);
    q.drop(ORDER);
    let no_order = q.take(NO_ORDER);
    q.drop(PICK);
    let [a, b] = q.numbers()[..] else { return None };
    let ((x, s), (y, t)) = (q.thing(a), q.thing(b));
    // Which number is that of all? "from 10", "out of 10" and "I have 10" say so; "choose 3" and "teams of 3" name the other
    let word = |k: usize, back: usize| k.checked_sub(back).map_or("", |k| q.w[k].as_str());
    let part_of = |k: usize| word(k, 1) == "of" && in_list(PARTS, word(k, 2));
    let all = |k: usize| matches!(word(k, 1), "from" | "have" | "has" | "are" | "given" | "between" | "among") || word(k, 1) == "of" && !part_of(k) || word(k, 1) == "the" && word(k, 2) == "from";
    let picks = |k: usize| in_list("choose|choosing|pick|picking|select|selecting|draw|elect|c", word(k, 1));
    let kinds = |s: &str| in_list("flavours|flavors|kinds|types|sorts|colours|colors|varieties", s.rsplit(' ').next().unwrap_or(""));
    // "3 people choose 10 books" asks something else
    if picks(b) && !s.is_empty() && !t.is_empty() && !same(&s, &t) { return None }
    let (n, k) = match (all(b) || picks(a) || part_of(a), all(a) || picks(b) || part_of(b)) {
        (true, false) => (y, x),
        (false, true) => (x, y),
        (false, false) if kinds(&t) => (y, x),
        (false, false) if x >= y => (x, y),
        (true, true) if all(b) && !all(a) => (y, x),
        (true, true) if all(a) && !all(b) => (x, y),
        _ => return None,
    };
    q.drop("size|members|taken|time|people|players|given|available|cream|ice|cone|pizza|pizzas|box|pack|menu|a time|cones|class|club|persons|sizes|there are|having|all|using|bowl|person");
    if order && no_order { return None }
    Some(match (order, again) {
        (true, Some(true)) => Expr::call("CodeCount", vec![lists(&[[k, n]]), Expr::bool(true)]),
        (true, _) => call("OrderedChoices", &[n, k]),
        (_, Some(true)) => call("ChoicesWithRepeats", &[n, k]),
        (_, None) if kind_again && !s.contains("topping") && !t.contains("topping") => call("ScoopChoices", &[n, k]),
        _ => call("ChoiceCount", &[n, k]),
    })
}
const POSTS: &str = "vice president|president|secretary|treasurer|chairman|chairwoman|chairperson|chair|vice captain|cocaptain|captain|goalkeeper|leader|deputy|speaker|gold|silver|bronze|first place|second place|third place|first|second|third|1st|2nd|3rd|fourth|4th|winner|runner up|vice chair|clerk|manager";
fn posts(q: &mut Q) -> Option<Expr> {
    let mut k = 0;
    while let Some((at, n)) = q.find(POSTS) {
        // "2 captains" would be another question
        if at > 0 && q.n(at - 1).is_some_and(|n| n > 1) { return None }
        q.used[at..at + n].fill(true);
        k += 1;
    }
    if k < 2 { return None }
    let [a] = q.numbers()[..] else { return None };
    let (n, _) = q.thing(a);
    q.drop(PICK);
    q.drop("take|takes|medals|medal|place|places|prize|prizes|awarded|award|given|give|be|win|members|people|among|runners|officers|club|class|candidates|race|assigned|assign|filled|fill|posts|students|group|team|members|finish|places");
    Some(call("OrderedChoices", &[n, k]))
}
fn from_groups(q: &mut Q) -> Option<Expr> {
    if !q.has(PICK) { return None }
    let v = q.numbers();
    if !matches!(v.len(), 4 | 6) { return None }
    let half = v.len() / 2;
    if !(v[half - 1]..v[half]).any(|k| matches!(q.w[k].as_str(), "from" | "of" | "have" | "has" | "are" | "there")) && !q.has("from") { return None }
    let x: Vec<(i64, String)> = v.iter().map(|k| q.thing(*k)).collect();
    // "2 of 5 men and 3 of 6 women", or first what is wanted and then what there is
    let (want, all) = x.split_at(half);
    let mut p = vec![];
    for (n, a) in want {
        let m: Vec<&(i64, String)> = all.iter().filter(|y| same(a, &y.1)).collect();
        let [m] = m[..] else { return None };
        p.push([*n, m.0]);
    }
    if p.iter().any(|p| p[0] > p[1]) && all.iter().all(|a| want.iter().any(|w| w.0 >= a.0 && same(&w.1, &a.1))) { p.iter_mut().for_each(|p| p.swap(0, 1)) }
    q.drop(PICK);
    q.drop("people|members|group|class|available|given|persons|both");
    Some(Expr::call("GroupChoices", vec![lists(&p)]))
}
/// "a committee of 4 from 5 men and 6 women with at least 2 women".
fn chosen_with(q: &mut Q) -> Option<Expr> {
    if !q.has(PICK) { return None }
    let v = q.numbers();
    let lone = |q: &Q| q.find("at least a|at least an").is_some();
    let [size, a, b, ref few @ ..] = v[..] else { return None };
    let (n, _) = q.thing(size);
    let ((x, s), (y, t)) = (q.thing(a), q.thing(b));
    if s.is_empty() || t.is_empty() || same(&s, &t) || size > a { return None }
    let (lo, hi, k) = match few {
        [f] => {
            let how = &q.w[..*f];
            let ends = |p: &[&str]| how.len() >= p.len() && how[how.len() - p.len()..].iter().zip(p).all(|(a, b)| a == b);
            if ![&["at", "least"][..], &["at", "most"], &["more", "than"], &["exactly"], &["with"], &["containing"], &["contain"], &["include"], &["includes"], &["contains"], &["including"]].iter().any(|p| ends(p)) { return None }
            let (least, most, more) = (ends(&["at", "least"]), ends(&["at", "most"]) || ends(&["no", "more", "than"]), ends(&["more", "than"]) && !ends(&["no", "more", "than"]));
            q.take("at least|at most|no more than|exactly|more than");
            let (n, w) = q.thing(*f);
            let k = q.w.iter().position(|x| *x == w)?;
            if least { (n, i64::MAX, k) } else if most { (0, n, k) } else if more { (n + 1, i64::MAX, k) } else { (n, n, k) }
        }
        [] if lone(q) => { let (k, _) = q.find("at least a|at least an")?; q.used[k..k + 4.min(q.w.len() - k)].fill(true); (1, i64::MAX, k + 3) }
        [] if q.has("no|only") => { let only = q.has("only"); let (k, _) = q.find("no|only")?; if k + 1 >= q.w.len() { return None } q.used[k..k + 2].fill(true); if only { (n, i64::MAX, k + 1) } else { (0, 0, k + 1) } }
        _ => return None,
    };
    let who = q.w.get(k)?.clone();
    let (first, second) = if same(&who, &s) { (x, y) } else if same(&who, &t) { (y, x) } else { return None };
    q.drop(PICK);
    q.drop("people|members|must|contain|contains|include|includes|included|has to|be|including|where|contained|persons|so that|containing|should");
    Some(Expr::call("ConditionedChoices", vec![Expr::from(n), Expr::from(first), Expr::from(second), ints(&[lo, hi.min(n.max(lo))])]))
}
fn subsets(q: &mut Q) -> Option<Expr> {
    if !q.take("subsets|subset") { return None }
    let v = q.numbers();
    let x: Vec<(i64, String)> = v.iter().map(|k| q.thing(*k)).collect();
    q.drop("set|elements|size|members|things|items|element");
    match x[..] { [(n, _)] => Some(call("SubsetCount", &[n])), [(k, _), (n, _)] if k <= n => Some(call("ChoiceCount", &[n, k])), _ => None }
}
/// Outfits and menus: one of each sort.
fn menu(q: &mut Q) -> Option<Expr> {
    if !q.take("outfits|outfit|meals|meal|menus|dinners|lunches|sandwiches|dress|get dressed|combinations|looks|cars|configurations") { return None }
    let mut v = q.numbers();
    // "three course meals": the number of sorts, which are listed as well
    if let Some(j) = v.iter().position(|k| q.w.get(k + 1).is_some_and(|w| w == "course")) {
        let k = v.remove(j);
        if q.n(k) != Some(v.len() as i64) { return None }
        q.used[k] = true;
    }
    q.drop("from a menu|from the menu|from a|from");
    if v.len() < 2 || q.has("out-of|choose|each|least|most") { return None }
    let x: Vec<(i64, String)> = v.iter().map(|k| q.thing(*k)).collect();
    if x.iter().any(|x| x.1.is_empty() || in_list("combination|digit|dial|places", &x.1)) || (1..x.len()).any(|k| x[..k].iter().any(|y| same(&x[k].1, &y.1))) { return None }
    q.drop("make|made|wear|put together|menu|wardrobe|offers|restaurant|course|three course|one of each|pairs of|owns|owned|person|choices|i have|she has|he has|she|he|give|create|serve|served|main|pair");
    Some(Expr::call("OneOfEach", vec![ints(&x.iter().map(|x| x.0).collect::<Vec<_>>())]))
}
fn in_teams(q: &mut Q) -> Option<Expr> {
    let into = q.take("split into|divide into|split up into|divided into");
    if !into && !q.take("split|divide|divided|partition|separate|put|grouped|arrange|break|assigned|sorted") || !q.has("teams|groups|pairs|teams of|groups of|couples") || !into && !q.take("into|in|in to") { return None }
    q.drop("into|in|equal|equally|equal sized|same size|up|be");
    let v = q.numbers();
    let pairs = q.take("pairs|couples");
    let x: Vec<(usize, (i64, String))> = v.iter().map(|k| (*k, q.thing(*k))).collect();
    q.drop("people|players|children|students|unnamed|the|groups|teams");
    let of = |q: &Q, k: usize| k > 0 && q.w[k - 1] == "of";
    match &x[..] {
        [(_, (n, _))] if pairs && n % 2 == 0 && *n > 1 => Some(call("EqualTeams", &[*n, n / 2])),
        [(_, (n, _)), (k, (s, _))] if of(q, *k) && *s > 0 && n % s == 0 && n > s => Some(call("EqualTeams", &[*n, n / s])),
        [(_, (n, _)), (_, (g, _))] if pairs && *n == 2 * g => Some(call("EqualTeams", &[*n, *g])),
        [(_, (n, _)), (_, (g, _))] if !pairs => Some(call("EqualTeams", &[*n, *g])),
        [(_, (n, _)), (_, (g, _)), (k, (s, _))] if of(q, *k) && g * s == *n => Some(call("EqualTeams", &[*n, *g])),
        [(_, (n, _)), rest @ ..] if rest.len() > 1 && rest.iter().map(|r| r.1.0).sum::<i64>() == *n => Some(Expr::call("TeamSplits", vec![ints(&rest.iter().map(|r| r.1.0).collect::<Vec<_>>())])),
        _ => None,
    }
}

// ---------- codes, numbers ----------
const SETS: &[(&str, i64)] = &[
    ("upper and lower case letters|upper and lowercase letters|uppercase and lowercase letters|lowercase and uppercase letters|lower and uppercase letters|lower and upper case letters", 52), ("letters or digits|letters and digits|letters and numbers|alphanumeric characters|alphanumeric|digits and letters|numbers and letters|letters or numbers", 36),
    ("lowercase letters|lower case letters|uppercase letters|upper case letters|capital letters|letters|letter", 26), ("digits|digit|numbers|number", 10), ("bits|bit|binary digits|binary", 2), ("vowels", 5), ("consonants", 21), ("hex digits|hexadecimal digits", 16)];
const CODES: &str = "passwords|password|pins|pin|pin codes|pin numbers|codes|code|license plates|licence plates|license plate|licence plate|number plates|plates|plate|car plates|strings|string|passcodes|passcode|words|bit strings|phone numbers|combinations|combination|locks|lock|combination lock|serial numbers|usernames|sequences|ids";
fn codes(q: &mut Q) -> Option<Expr> {
    if !q.has(CODES) { return None }
    let word = q.has("words");
    let again = q.again();
    let mut v: Vec<[i64; 2]> = vec![];
    for k in q.numbers() {
        // "3 letters", "4 digit", and bare characters whose sort is said elsewhere
        let Some((n, size)) = q.n(k).zip(SETS.iter().find_map(|(w, s)| w.split('|').find(|w| w.split(' ').enumerate().all(|(j, x)| q.w.get(k + 1 + j).is_some_and(|y| y == x && !q.used[k + 1 + j]))).map(|w| (w.split(' ').count(), *s)))) else { continue };
        q.used[k..=k + size.0].fill(true);
        // "from 26 letters" says which signs there are, and is not one more group of places
        let from = (0..k).rev().find(|j| !matches!(q.w[*j].as_str(), "the" | "only" | "just" | "these")).map(|j| q.w[j].as_str());
        if matches!(from, Some("from" | "out-of")) || !v.is_empty() && matches!(from, Some("using" | "with" | "of")) {
            let [one] = &mut v[..] else { return None };
            if one[1] != size.1 || n < 1 { return None }
            q.drop("from|out-of|using|with|of");
            one[1] = n;
            break;
        }
        v.push([n, size.1]);
    }
    if v.is_empty() {
        let [k] = q.numbers()[..] else { return None };
        q.used[k] = true;
        if !q.take("characters|character|chars|symbols|signs|places|long|length|letter|dials|wheels") && !(k > 0 && q.take("of length|length")) { return None }
        // What may stand there has to be said
        let size = SETS.iter().find(|s| q.take(s.0))?.1;
        v.push([q.n(k)?, size]);
    }
    q.drop("followed by|then|made|make|using|use|consisting|contain|contains|containing|create|created|each|character|long|allowed|only|english|alphabet|be|form|formed|car|open");
    if v.iter().all(|p| p[1] == 2) { q.drop("binary") }
    q.drop(CODES);
    // "4 digit numbers" are read elsewhere: a number does not begin with 0
    // and 26 letters are the alphabet, not so many places
    if word && v.iter().any(|p| p[1] == 10) || v.iter().any(|p| p[0] < 1 || *p == [26, 26]) { return None }
    Some(Expr::call("CodeCount", vec![lists(&v), Expr::bool(again != Some(false))]))
}
fn digit_numbers(q: &mut Q) -> Option<Expr> {
    let (k, _) = q.find("digit")?;
    let n = q.n(k.checked_sub(1)?)?;
    q.used[k - 1] = true;
    q.used[k] = true;
    // "4 digit even numbers" and "even 4 digit numbers"
    let own = [("only even digits|even digits only|all even digits|all digits even|even digits", [0, 2, 4, 6, 8]), ("only odd digits|odd digits only|all odd digits|all digits odd|odd digits", [1, 3, 5, 7, 9])].into_iter().find(|x| q.take(x.0)).map(|x| x.1);
    let rest = if own.is_some() { None } else if q.take("even") { Some([2, 0]) } else if q.take("odd") { Some([2, 1]) } else { None };
    let again = q.again();
    if !q.take("numbers|integers|whole numbers|natural numbers") { return None }
    let rest = if rest.is_none() && q.take("divisible by|multiples of") { let d = *q.numbers().first()?; q.used[d] = true; Some([q.n(d)?, 0]) } else { rest };
    let v = q.numbers();
    let mut set: Vec<i64> = v.iter().filter_map(|k| q.n(*k)).collect();
    if let Some(d) = own { if !set.is_empty() { return None } set = d.to_vec() }
    if set.is_empty() { q.drop("digits|all|the digits") } else {
        q.take("the digits|digits|digit|the numbers");
        // "from the digits 1 to 5"
        if let ([a, b], true) = (&set[..], v.len() == 2 && (v[0] + 1..v[1]).any(|k| q.w[k] == "to") && v[1] == v[0] + 2) { set = (*a..=*b).collect() }
        v.iter().for_each(|k| q.used[*k] = true);
        if set.iter().any(|d| *d > 9) { return None }
    }
    q.drop("formed|made|make|using|form|created|create|written|positive|use|used|be|made up|digits|using only|only");
    let set = if set.is_empty() { Expr::sym("All") } else { ints(&set) };
    let again = again.map_or(Expr::sym("Automatic"), Expr::bool);
    Some(Expr::call("DigitNumbers", vec![Expr::from(n), set, again, rest.map_or(Expr::sym("None"), |r| ints(&r))]))
}

// ---------- pairs, sharing, being sure ----------
fn handshakes(q: &mut Q) -> Option<Expr> {
    if !q.take("handshakes|handshake|shake hands|shakes hands|shook hands|clink glasses|clinks glasses|clinks|clink|hugs|hug|high fives|toast each other|exchange handshakes|shaking hands") { return None }
    q.drop("handshakes|shake hands|shakes hands|shook hands|clinks|clink|hugs|hug|glasses|glass");
    let [k] = q.numbers()[..] else { return None };
    let back = q.take("how many people|how many guests|how many persons|how many were");
    let n = if back { q.used[k] = true; q.n(k)? } else { q.thing(k).0 };
    q.drop("everyone|everybody|each|each other|every|person|people|guests|other|else|once|exactly|all|with|one another|another|party|room|meeting|between|among|made|took|take|place|if|were|was|happen|at|make|exchanged|exchange|altogether|persons|with everyone|guest|hands|one|other person");
    Some(call(if back { "HandshakePeople" } else { "HandshakeCount" }, &[n]))
}
fn shared(q: &mut Q) -> Option<Expr> {
    if !(q.has("into") && q.take("sort|sorted")) && !q.take("give|given|distribute|distributed|share|shared|hand out|divide|divided|put|place|placed|deal|spread|drop|allocate") || q.has("teams|groups|envelopes|row") { return None }
    let least = q.take("each gets at least one|everyone gets at least one|every child gets at least one|each child gets at least one|each person gets at least one|everybody gets at least one|at least one each|at least one|each gets something|no box is empty|no box empty|none empty|no child gets nothing|no empty box|no empty boxes");
    let mut few = i64::from(least);
    if let Some(k) = (2..q.w.len()).find(|k| !q.used[*k] && q.w[k - 2] == "at" && q.w[k - 1] == "least" && q.n(*k).is_some()) {
        few = q.n(k)?;
        q.used[k - 2..=k].fill(true);
        if !q.take("each|everyone|everybody|every") { return None }
    }
    if few > 0 { q.drop("each|every|everyone|child|person|box|gets|get|must|contains|has|contain|so that|kid|friend|such that") }
    // "5 distinct balls into 3 identical boxes": each word belongs to the number before it, and boxes that are alike are
    // counted in another way than boxes that differ
    const LIKE: &str = "identical|indistinguishable|alike|unlabeled|unlabelled|indistinct";
    const UNLIKE: &str = "distinct|distinguishable|different|labeled|labelled|distinctive";
    let said = |q: &Q, k: usize, all: &str| (k + 1..(k + 3).min(q.w.len())).take_while(|j| q.n(*j).is_none()).any(|j| in_list(all, &q.w[j]));
    if let [a, b] = q.numbers()[..] {
        if said(q, b, LIKE) {
            // Whether the things are alike decides, so it has to be said
            let (same, differ) = (said(q, a, LIKE), said(q, a, UNLIKE));
            if same == differ || few > 1 { return None }
            q.drop(LIKE);
            q.drop(UNLIKE);
            let (n, k) = (q.thing(a).0, q.thing(b).0);
            q.drop("into|in|among|between|boxes|box|all|so that");
            return Some(Expr::call("SameBoxes", vec![Expr::from(n), Expr::from(k), Expr::bool(same), Expr::bool(few > 0)]));
        }
        // Boxes that differ are what is counted below, and the word is about the boxes alone
        if said(q, b, UNLIKE) { for j in b + 1..(b + 3).min(q.w.len()) { if in_list(UNLIKE, &q.w[j]) { q.used[j] = true } } }
    }
    let alike = q.take("identical|indistinguishable|equal|the same|alike|same");
    let other = !alike && (q.take("distinct|distinguishable|labelled|labeled") || q.w.windows(2).enumerate().any(|(k, p)| q.n(k).is_some() && p[1] == "different"));
    let [a, b] = q.numbers()[..] else { return None };
    let ((n, s), (k, t)) = (q.thing(a), q.thing(b));
    // People are not shared out, and pairs get nothing
    if in_list("people|persons|children|kids|students|pupils|players|men|women|boys|girls|friends|guests", &s) || in_list("pairs|teams|groups|halves|rows", &t) { return None }
    if !(a..b).any(|j| matches!(q.w[j].as_str(), "to" | "among" | "between" | "into" | "in" | "amongst")) { return None }
    q.drop("among|amongst|between|into|children|people|boxes|kids|identical");
    let p = [n, k].map(Expr::from);
    Some(if alike { call("ShareAlike", &[n, k, few]) } else {
        if few > 1 { return None }
        let head = if other { "ShareDifferent" } else { "ShareWays" };
        Expr::call(head, p.into_iter().chain([Expr::bool(few > 0)]).collect())
    })
}
/// "how many 5 card hands have exactly 2 aces": so many of a sort that a deck has so many of.
fn cards(q: &mut Q) -> Option<Expr> {
    if !q.take("card hands|card hand|card poker hands|cards|card") { return None }
    q.drop("hands|hand|poker|deck|52 cards|contain|contains|containing|with|standard|getting|dealt|drawn|draw|different|include");
    const SORTS: &[(&str, i64)] = &[("aces|ace", 4), ("kings|king", 4), ("queens|queen", 4), ("jacks|jack", 4), ("tens", 4), ("hearts|heart", 13), ("spades|spade", 13), ("clubs|club", 13), ("diamonds|diamond", 13), ("face cards|face card", 12), ("red cards|red card|red", 26), ("black cards|black card|black", 26)];
    let of = SORTS.iter().find(|s| q.take(s.0))?.1;
    let least = q.take("at least");
    let most = !least && q.take("at most|no more than");
    let none = !least && !most && q.take("no");
    if !least && !most { q.take("exactly"); }
    let v = q.numbers();
    let n = q.n(*v.first()?)?;
    q.used[v[0]] = true;
    let k = match (&v[1..], none) { ([], true) => 0, ([k], false) => { q.used[*k] = true; q.n(*k)? } _ => return None };
    if n > 52 || k > n { return None }
    let few = if least { [k, n] } else if most { [0, k] } else { [k, k] };
    Some(Expr::call("ConditionedChoices", vec![Expr::from(n), Expr::from(of), Expr::from(52 - of), ints(&few)]))
}
/// "how many games if 10 teams all play each other twice".
fn games(q: &mut Q) -> Option<Expr> {
    if !q.take("games|matches|game|fixtures") || !q.take("play each other|plays each other|play against each other|play one another|plays every other team|play every other team|plays against every other team|plays every other player|plays all the others|round robin") { return None }
    let times = if q.take("twice|two times|home and away") { 2 } else if q.take("three times") { 3 } else { q.take("once|exactly once"); 1 };
    let [k] = q.numbers()[..] else { return None };
    q.thing(k);
    q.drop("games|matches|teams|team|players|player|all|each|every|tournament|league|played|needed|once|other|everyone|everybody");
    Some(call("MatchCount", &[q.n(k)?, times]))
}
/// "how many people do you need so that two share a birthday month" needs the thirteenth. For the day most people mean an even
/// chance, so there it has to be said that it is to be certain.
fn birthdays(q: &mut Q) -> Option<Expr> {
    let month = q.take("birthday month|birth month|birthday months|month of birth|born in the same month|birthdays in the same month|birthday in the same month");
    if !month && !q.take("birthday|birthdays|birthdate") { return None }
    let certain = q.take("to be sure|to be certain|to guarantee|for sure|be sure|be certain|guaranteed|guarantee|certainly|must|sure|certain");
    if !month && !certain { return None }
    let v = q.numbers();
    let k = match v[..] { [k] => { q.used[k] = true; q.n(k)? } _ => return None };
    q.drop("need|needed|people|persons|so that|such that|share|have|same|of them|must|at least|to|room|necessary|sure|do|i|same day");
    if k < 2 { return None }
    Some(call("DrawsToBeSure", &[if month { 12 } else { 366 }, k]))
}
/// "4 couples in a row with each couple together".
fn couples(q: &mut Q) -> Option<Expr> {
    if !q.take("married couples|couples|pairs of twins") || !q.take(TOGETHER) || q.has(NOT) || q.has("table|circle|ring|round") { return None }
    let [k] = q.numbers()[..] else { return None };
    let n = q.n(k).filter(|n| (1..=100).contains(n))?;
    q.used[k] = true;
    q.drop("each couple|every couple|the couples|couple|couples|all|each|every");
    q.drop(WHO);
    q.drop(PLACES);
    q.drop(VERBS);
    Some(Expr::call("BlockArrangements", vec![ints(&vec![2; n as usize])]))
}
/// Socks in the dark.
fn sure(q: &mut Q) -> Option<Expr> {
    if !q.take("to be sure|to be certain|to guarantee|to make sure|for sure|guarantee|to ensure|be sure|be certain|guaranteed") && !(q.has("dark|blindly") && q.has("pair|match")) { return None }
    let pair = q.take("to have a matching pair|to get a matching pair|to have a pair|to get a pair|a pair|a matching pair|matching pair|one pair|pair|matching socks|a match|match");
    let v = q.numbers();
    let x: Vec<(i64, String)> = v.iter().map(|k| q.thing(*k)).collect();
    let colours = |s: &str| in_list("colours|colors|kinds|types|sorts", s);
    let (c, k) = match &x[..] { [(c, s)] if pair && colours(s) => (*c, 2), [(c, s), (k, _)] | [(k, _), (c, s)] if !pair && colours(s) => (*c, *k), _ => return None };
    q.drop("socks|sock|gloves|marbles|balls|must|need|draw|take|pull|pulled|drawn|taken|out|drawer|of|the same colour|the same color|same colour|same color|one colour|one color|dark|have|having|get|getting|picked|pick|colour|color|i|blindly|same|bag|to|grab");
    Some(call("DrawsToBeSure", &[c, k]))
}

// ---------- paths, money, tasks ----------
fn stairs(q: &mut Q) -> Option<Expr> {
    if !q.take("climb|climbing|go up|walk up|get up|run up|go upstairs") { return None }
    let v = q.numbers();
    let (n, s) = (*v.first()?, &v[1..]);
    let (all, _) = q.thing(n);
    let mut step: Vec<i64> = s.iter().filter_map(|k| q.n(*k)).collect();
    s.iter().for_each(|k| q.used[*k] = true);
    if let ([a, b], true) = (&step[..], s.len() == 2 && s[1] == s[0] + 2 && q.w[s[0] + 1] == "to") { step = (*a..=*b).collect() }
    if step.is_empty() { return None }
    q.drop("steps|step|stairs|stair|staircase|taking|take|at a time|time|either|using|if|flight|each time|jumping|going|climbing|only|once|at once|stairs at once");
    Some(Expr::call("StairWays", vec![Expr::from(all), ints(&step)]))
}
fn steps_in_grid(q: &mut Q) -> Option<Expr> {
    if !q.take("grid|chessboard|board|lattice|city blocks") || !q.take("ways from|paths|path|routes|route|walk|shortest paths|get|go|move|walks|robot|shortest ways|shortest routes|ways through|through") { return None }
    // "5x3" is one word
    if let Some(k) = q.w.iter().position(|w| w.split_once(['x', '×']).is_some_and(|(a, b)| number(a).is_some() && number(b).is_some())) {
        let (a, b) = q.w[k].split_once(['x', '×']).map(|(a, b)| (a.to_string(), b.to_string()))?;
        q.w.splice(k..=k, [a.clone(), "x".into(), b.clone()]);
        q.raw.splice(k..=k, [a, "x".into(), b]);
        q.used.splice(k..=k, [false; 3]);
    }
    let [a, b] = q.numbers()[..] else { return None };
    if b != a + 2 || !matches!(q.w[a + 1].as_str(), "x" | "by" | "×") { return None }
    let v = [q.n(a)?, q.n(b)?];
    q.used[a..=b].fill(true);
    q.drop("shortest|paths|lattice|walk|get|go|move|moving|from the bottom left to the top right|bottom left to the top right|corner to corner|corner to the opposite corner|one corner to the opposite corner|one corner to the other|one corner to another|top left to bottom right|the top left to the bottom right|bottom left to top right|top left corner to the bottom right corner|only right and down|right and down|only right and up|right and up|only down and right|down and right|robot|across|only|through|squares|opposite corners|between opposite corners|city|blocks|corner");
    Some(call("GridWays", &v))
}
fn tiles(q: &mut Q) -> Option<Expr> {
    if !q.take("dominoes|dominos|domino|2x1 tiles|1x2 tiles|domino tilings") { return None }
    q.drop("tile|tiled|cover|covered|fill|filled|tilings|tiling|board|grid|rectangle|using|completely|chessboard|domino|be|floor|strip");
    if let Some(k) = (0..q.w.len()).find(|k| !q.used[*k] && q.w[*k].split_once(['x', '×']).is_some()) {
        let (a, b) = q.w[k].split_once(['x', '×'])?;
        q.used[k] = true;
        return Some(call("DominoTilings", &[number(a)?, number(b)?]));
    }
    let [a, b] = q.numbers()[..] else { return None };
    if b != a + 2 || !matches!(q.w[a + 1].as_str(), "x" | "by" | "×") { return None }
    q.used[a..=b].fill(true);
    Some(call("DominoTilings", &[q.n(a)?, q.n(b)?]))
}
/// "how many ways to make change for a dollar", "ways to make 50 cents with quarters and dimes".
fn change(t: &str) -> Option<Expr> {
    let all = fold(t.trim().trim_end_matches(['?', '.', '!']));
    let mut t = &all[..];
    let mut cut = |all: &[&str]| -> bool { match all.iter().find_map(|w| t.strip_prefix(w)) { Some(r) => { t = r.trim_start(); true } None => false } };
    cut(&["in "]);
    if !cut(&["how many different ways", "how many ways", "how many possible ways", "number of ways", "the number of ways", "ways", "what are the ways", "all ways", "show all ways"]) { return None }
    cut(&["are there to", "are there", "can you", "can i", "can we", "is there to", "to", "of", "can"]);
    if !cut(&["make change for", "make change of", "give change for", "making change for", "break", "change", "making", "make up", "make", "pay", "get change for", "split", "form"]) { return None }
    // The one coin of the whole amount is a way to make it, and no change for it
    let whole = !["change", "break", "split"].iter().any(|w| all[..all.len() - t.len()].contains(w));
    let (sum, with) = [" using only ", " with only ", " using ", " with ", " out of ", " in ", " from "].iter().find_map(|w| t.split_once(w)).map_or((t, None), |(a, b)| (a, Some(b)));
    let with = with.map(|w| w.trim().trim_end_matches(" only")).filter(|w| !matches!(*w, "coins" | "coin" | "change" | "us coins" | "american coins" | "british coins" | "euro coins"));
    match (money::amount(sum), with) {
        (Some((n, c)), None) if whole && money::coins(&Expr::str(c)).is_some_and(|v| v.contains(&n)) => Some(Expr::call("ChangeWays", vec![Expr::from(n), Expr::ints(money::coins(&Expr::str(c))?.into_iter().filter(|x| *x <= n).collect())])),
        (Some((n, c)), None) => Some(Expr::call("ChangeWays", vec![Expr::from(n), Expr::str(c)])),
        (Some((n, _)), Some(w)) => Some(Expr::call("ChangeWays", vec![Expr::from(n), money::read_coins(w)?])),
        (None, Some(w)) => Some(Expr::call("ChangeWays", vec![Expr::from(number(sum)?), money::read_coins(w).filter(|_| w.chars().any(|c| c.is_ascii_digit()))?])),
        _ => None,
    }
}
/// "(2, 3)" as a point.
pub fn point(t: &str) -> Option<[i64; 2]> {
    let (a, b) = t.trim().trim_matches(['(', ')', '{', '}']).split_once(',')?;
    Some([a.trim().parse().ok()?, b.trim().parse().ok()?])
}
/// "how many paths from (0,0) to (4,3) avoiding (2,1)".
fn points(t: &str) -> Option<Expr> {
    let t = fold(t.trim().trim_end_matches(['?', '.']));
    if !["path", "route", "ways"].iter().any(|w| t.contains(w)) { return None }
    let mut p = vec![];
    let mut rest = String::new();
    let mut left = &t[..];
    while let Some((a, b)) = left.split_once('(') { let (x, c) = b.split_once(')')?; p.push(point(x)?); rest.push_str(a); rest.push('@'); left = c }
    rest.push_str(left);
    let words: Vec<&str> = rest.split(|c: char| c.is_whitespace() || c == ',').filter(|w| !w.is_empty()).collect();
    let known = |w: &&str| in_list("how|many|lattice|paths|path|shortest|routes|are|there|from|@|to|number|of|ways|the|get|go|right|and|up|steps|only|moving|with|a|grid|in|on|can|you|and|that|do|which|going", w);
    let (shut, through) = (["avoiding", "avoid", "not"].iter().any(|w| words.contains(w)), words.contains(&"through"));
    if !words.iter().all(|w| known(w) || in_list("avoiding|avoid|not|through|pass|points|point", w)) { return None }
    let [a, b, more @ ..] = &p[..] else { return None };
    let move_to = |q: &[i64; 2]| [q[0] - a[0], q[1] - a[1]];
    let e = move_to(b);
    if e.iter().any(|n| *n < 0) { return None }
    match (more, shut, through) {
        ([], false, false) => Some(Expr::call("GridPaths", vec![Expr::from(e[0]), Expr::from(e[1]), Expr::list(vec![])])),
        ([x], false, true) => Some(Expr::call("GridPathsThrough", vec![Expr::from(e[0]), Expr::from(e[1]), ints(&move_to(x))])),
        ([_, ..], true, _) => Some(Expr::call("GridPaths", vec![Expr::from(e[0]), Expr::from(e[1]), lists(&more.iter().map(move_to).collect::<Vec<_>>())])),
        _ => None,
    }
}
/// "in how many orders can a, b, c, d be done if a is before b and c before d".
fn tasks(t: &str) -> Option<Expr> {
    let t = fold(t.trim().trim_end_matches(['?', '.']));
    let t = ["in how many orders can ", "how many orders of ", "how many ways to order ", "how many orders are there for ", "in how many ways can "].iter().find_map(|w| t.strip_prefix(w))?;
    let (all, rules) = [" if ", " where ", " when ", " with ", " such that "].iter().find_map(|w| t.split_once(w))?;
    let all = [" be done", " be ordered", " be finished", " happen", " i do", " be arranged"].iter().fold(all, |a, w| a.trim_end_matches(w));
    let v = crate::parts::things(all)?;
    let mut r = vec![];
    for p in rules.replace(" and ", ",").split(',').map(str::trim).filter(|p| !p.is_empty()) {
        let (a, b) = [" must come before ", " has to come before ", " must be done before ", " comes before ", " is before ", " must be before ", " before "].iter().find_map(|w| p.split_once(w))?;
        let name = |t: &str| (0..v.len()).filter_map(|k| v.at(k)).find(|x| x.as_str().map_or_else(|| x.to_string() == t.trim(), |s| s == t.trim()));
        r.push(Expr::call("Rule", vec![name(a)?, name(b)?]));
    }
    if r.is_empty() { None } else { Some(Expr::call("TaskOrders", vec![v, Expr::list(r)])) }
}
