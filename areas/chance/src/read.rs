//! What people type about chance, as values: how many, which faces, which cards, what is in the bag, and a chance itself.
use quod_area::{fold, unit};
use quod_expr::Expr;
use quod_num::Rat;

pub fn s(t: &str) -> Expr {
    Expr::str(t)
}
pub fn list(v: Vec<Expr>) -> Expr {
    Expr::list(v)
}
pub fn rule(a: &str, b: Expr) -> Expr {
    Expr::call("Rule", vec![s(a), b])
}
const NUMBERS: [&str; 21] = ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen", "twenty"];
pub fn number(t: &str) -> Option<i64> {
    let t = fold(t.trim());
    match &t[..] {
        "a" | "an" | "once" => Some(1),
        "twice" => Some(2),
        "a dozen" => Some(12),
        _ if t.ends_with(" million") => t[..t.len() - 8].replace(',', "").parse::<f64>().ok().filter(|x| (0.0..1e6).contains(x)).map(|x| (x * 1e6).round() as i64),
        _ => t.strip_suffix(" times").unwrap_or(&t).replace(',', "").parse().ok().filter(|n| *n >= 0).or_else(|| NUMBERS.iter().position(|n| *n == t.strip_suffix(" times").unwrap_or(&t)).map(|k| k as i64)),
    }
}
pub fn is_many(e: &Expr) -> bool {
    e.as_i64().is_some_and(|n| n > 0)
}
pub fn many(t: &str) -> Option<Expr> {
    number(t).filter(|n| *n > 0).map(Expr::from)
}

// ---------- how many of them ----------
/// `{2, 5}`: from 2 to 5; `{2, Infinity}`: at least 2; `"all"`: every one.
pub fn span(e: &Expr) -> Option<(i64, Option<i64>)> {
    match e.args_of("List")? { [a, b] => Some((a.as_i64().filter(|a| *a >= 0)?, if b.is_sym("Infinity") { None } else { Some(b.as_i64().filter(|b| *b >= 0)?) })), _ => None }
}
pub fn is_count(e: &Expr) -> bool {
    e.as_str() == Some("all") || span(e).is_some()
}
fn between(a: i64, b: Option<i64>) -> Expr {
    list(vec![Expr::from(a), b.map_or(Expr::sym("Infinity"), Expr::from)])
}
const LEAST: &[&str] = &["at least", "no fewer than", "no less than", "not less than", "a minimum of", ">="];
const MOST: &[&str] = &["at most", "up to", "no more than", "not more than", "a maximum of", "<="];
const OVER: &[&str] = &["more than", "greater than", "over", "above", "higher than", "bigger than", "larger than", ">"];
const UNDER: &[&str] = &["fewer than", "less than", "under", "below", "lower than", "smaller than", "<"];
const JUST: &[&str] = &["exactly", "precisely", "only", "just", "equal to", "equals", "of", "is", "="];
fn after<'t>(t: &'t str, all: &[&str]) -> Option<&'t str> {
    all.iter().filter_map(|w| t.strip_prefix(w)).map(str::trim_start).next().filter(|r| !r.is_empty())
}
/// "at least 2", "2 or more", "between 2 and 5", "exactly 3", "3", "no", "all".
pub fn count(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let t = &t[..];
    let end = |all: &[&str]| all.iter().find_map(|w| number(t.strip_suffix(w)?));
    Some(match t {
        "no" | "none" | "not a" | "not a single" | "never" => between(0, Some(0)),
        "all" | "both" | "only" | "every" | "nothing but" => s("all"),
        "some" | "any" | "a" | "an" => between(1, None),
        _ => if let Some(n) = after(t, LEAST).and_then(number) { between(n, None) }
            else if let Some(n) = after(t, MOST).and_then(number) { between(0, Some(n)) }
            else if let Some(n) = after(t, OVER).and_then(number) { between(n + 1, None) }
            else if let Some(n) = after(t, UNDER).and_then(number).filter(|n| *n > 0) { between(0, Some(n - 1)) }
            else if let Some(n) = end(&[" or more", " or higher", " or above", " or greater", " or better", " or over", "+"]) { between(n, None) }
            else if let Some(n) = end(&[" or fewer", " or less", " or lower", " or below", " or under"]) { between(0, Some(n)) }
            else if let Some((a, b)) = t.strip_prefix("between ").and_then(|r| r.split_once(" and ")).or_else(|| t.strip_prefix("from ").unwrap_or(t).split_once(" to ")).or_else(|| t.split_once('-')).or_else(|| t.split_once(" or ")) {
                let (a, b) = (number(a)?, number(b)?);
                if a > b || t.contains(" or ") && b != a + 1 { return None }
                between(a, Some(b))
            } else { let n = after(t, JUST).and_then(number).or_else(|| number(t))?; between(n, Some(n)) },
    })
}
/// The same beside a side of a die, where "a 6" is no number of sixes.
pub fn dice_count(t: &str) -> Option<Expr> {
    if matches!(&fold(t.trim())[..], "a" | "an" | "any" | "some") { None } else { count(t) }
}
pub fn count_said(e: &Expr) -> String {
    match span(e) {
        None => "all".into(),
        Some((0, Some(0))) => "no".into(),
        Some((a, None)) => format!("at least {a}"),
        Some((0, Some(b))) => format!("at most {b}"),
        Some((a, Some(b))) if a == b => format!("exactly {a}"),
        Some((a, Some(b))) => format!("{a} to {b}"),
    }
}

// ---------- a chance ----------
/// 30%, 0.3, 1/6, "1 in 6": a fraction from 0 to 1.
pub fn chance(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let t = t.strip_prefix("a ").unwrap_or(&t);
    let t = t.strip_suffix(" chance").unwrap_or(t);
    let half = |t: &str| match t { "half" => Some(Rat::frac(1, 2)), "even" | "fifty fifty" | "50/50" => Some(Rat::frac(1, 2)), _ => None };
    let r = if let Some(p) = t.strip_suffix('%').or(t.strip_suffix(" percent")).or(t.strip_suffix(" per cent")) { &unit::number(p.trim())? / &Rat::from(100) }
        else if let Some((a, b)) = t.split_once(" in ").or_else(|| t.split_once(" out of ")) { let b = Rat::from(number(b).filter(|b| *b > 0)?); &Rat::from(number(a)?) / &b }
        else { half(t).or_else(|| unit::number(t))? };
    Some(Expr::rat(r)).filter(is_chance)
}
pub fn is_chance(e: &Expr) -> bool {
    e.as_rat().is_some_and(|r| !r.is_neg() && r <= Rat::one()) || e.as_real().is_some_and(|x| (0.0..=1.0).contains(&x))
}
/// "1 in 6" alone, which needs no other word to be a chance.
pub fn one_in(t: &str) -> Option<Expr> {
    if fold(t).contains(" in ") { chance(t) } else { None }
}
/// "95th", "95": the place among a hundred.
pub fn percentile(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let t = t.trim_end_matches('%').trim_end_matches("st").trim_end_matches("nd").trim_end_matches("rd").trim_end_matches("th").trim();
    unit::number(t).map(|r| &r / &Rat::from(100)).filter(|r| !r.is_neg() && !r.is_zero() && *r < Rat::one()).map(Expr::rat)
}
/// "6 from 49", "6/49", "5 of 69 and 1 of 26": how many are drawn of how many, twice if there is a second drum.
pub fn game(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let v: Option<Vec<Vec<i64>>> = t.split([',', '+']).flat_map(|p| p.split(" and ")).flat_map(|p| p.split(" plus ")).map(|p| {
        let (a, b) = [" out of ", " from ", " of ", " in ", "/"].iter().find_map(|w| p.split_once(w))?;
        Some(vec![number(a)?, number(b.trim().trim_end_matches(" numbers").trim_end_matches(" balls"))?])
    }).collect();
    v.map(|v| Expr::ints(v.concat())).filter(is_game)
}
pub fn is_game(e: &Expr) -> bool {
    let v: Option<Vec<i64>> = e.args().iter().map(Expr::as_i64).collect();
    e.is_list() && v.is_some_and(|v| matches!(v.len(), 2 | 4) && v.chunks(2).all(|c| c[0] > 0 && c[1] > 0 && c[1] <= 10_000))
}
pub fn game_said(e: &Expr) -> String {
    e.args().chunks(2).map(|c| format!("{} from {}", c[0], c[1])).collect::<Vec<_>>().join(" and ")
}
pub fn plain(t: &str) -> Option<Expr> {
    unit::number(t.trim()).map(Expr::rat)
}
/// The same or one with a unit, as heights have.
pub fn valued(t: &str) -> Option<Expr> {
    plain(t).or_else(|| unit::read(t).filter(|e| real(e).is_some()))
}
/// Up to three figures that count, and never 100 or 0 for what is only near.
pub fn percent(p: f64) -> String {
    let x = 100.0 * p;
    // No bar at all adds up to -0
    if x == 0.0 || x == 100.0 { return format!("{}%", x.abs()) }
    let small = x.min(100.0 - x);
    if small < 1e-7 { return if x < 50.0 { format!("{x:.2e}%") } else { "almost 100%".into() } }
    let digits = (2 - small.log10().floor() as i32).clamp(0, 12) as usize;
    // 31.25 is 31.3 for people, and 31.2 for the machine
    let t = format!("{:.digits$}", x * (1.0 + 1e-14));
    format!("{}%", if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.') } else { &t })
}
pub fn chance_said(e: &Expr) -> String {
    match e.as_rat() { Some(r) => percent(r.to_f64()), None => e.as_real().map_or(e.to_string(), percent) }
}

// ---------- dice ----------
/// Which faces count: `Faces[6]`, `{4, Infinity}`, `"even"`.
pub fn faces(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let mut t = &t[..];
    for w in ["a ", "an ", "the "] { t = t.strip_prefix(w).unwrap_or(t); }
    for w in ["number ", "face ", "side "] { t = t.strip_prefix(w).unwrap_or(t); }
    let one = |t: &str| {
        let t = t.trim();
        let t = t.strip_prefix("a ").or(t.strip_prefix("an ")).unwrap_or(t);
        let w = match t { "sixes" => "six", t => t.strip_suffix("'s").or(t.strip_suffix('s').filter(|w| NUMBERS.contains(w) || w.parse::<i64>().is_ok())).unwrap_or(t) };
        number(w).filter(|n| *n > 0 && !matches!(w, "once" | "twice" | "a" | "an"))
    };
    if t.contains(" and ") {
        return t.split(" and ").map(|x| one(x).map(Expr::from)).collect::<Option<_>>().map(|v| Expr::call("AllFaces", v));
    }
    Some(match t {
        "even number" | "even numbers" | "even" | "evens" => s("even"),
        "odd number" | "odd numbers" | "odd" | "odds" => s("odd"),
        "prime number" | "prime numbers" | "prime" | "primes" => s("prime"),
        _ => if let Some(n) = after(t, LEAST).and_then(one) { between(n, None) }
            else if let Some(n) = after(t, MOST).and_then(one) { between(1, Some(n)) }
            else if let Some(n) = after(t, OVER).and_then(one) { between(n + 1, None) }
            else if let Some(n) = after(t, UNDER).and_then(one) { between(1, Some(n - 1)) }
            else if let Some(n) = [" or more", " or higher", " or above", " or better", " or greater"].iter().find_map(|w| one(t.strip_suffix(w)?)) { between(n, None) }
            else if let Some(n) = [" or less", " or lower", " or below"].iter().find_map(|w| one(t.strip_suffix(w)?)) { between(1, Some(n)) }
            else { let v: Option<Vec<Expr>> = t.replace(" or ", ",").split(',').map(|x| one(x).map(Expr::from)).collect(); Expr::call("Faces", v?) },
    })
}
pub fn is_faces(e: &Expr) -> bool {
    matches!(e.as_str(), Some("even" | "odd" | "prime")) || span(e).is_some() || e.args_of("Faces").or(e.args_of("AllFaces")).is_some_and(|v| !v.is_empty() && v.iter().all(is_many))
}
pub fn faces_said(e: &Expr) -> String {
    match (e.as_str(), e.args_of("Faces")) {
        (Some(w), _) => format!("{w} number"),
        (_, Some(v)) => v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" or "),
        _ => match span(e) { Some((a, None)) => format!("{a} or more"), Some((a, Some(b))) => format!("{a} to {b}"), None => String::new() },
    }
}
/// The faces themselves on a die with so many sides.
pub fn which(e: &Expr, sides: i64) -> Vec<i64> {
    let prime = |n: i64| n > 1 && (2..n).take_while(|d| d * d <= n).all(|d| n % d != 0);
    let ok = |n: &i64| match (e.as_str(), e.args_of("Faces"), span(e)) {
        (Some("even"), ..) => n % 2 == 0,
        (Some("odd"), ..) => n % 2 == 1,
        (Some(_), ..) => prime(*n),
        (_, Some(v), _) => v.iter().any(|x| x.as_i64() == Some(*n)),
        (.., Some((a, b))) => *n >= a && b.is_none_or(|b| *n <= b),
        _ => false,
    };
    (1..=sides).filter(ok).collect()
}
/// "die", "2 dice", "3d6", "a 20-sided die", "two d8": how many, and with how many sides.
pub fn dice(t: &str) -> Option<Expr> {
    let t = fold(t.trim()).replace("-sided", " sided").replace("sided ", "sided");
    let t = ["a fair ", "fair ", "a standard ", "a normal "].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(&t);
    let pair = |n: i64, d: i64| (n > 0 && d > 1).then(|| Expr::call("DiceSet", vec![Expr::from(n), Expr::from(d)]));
    if let Some((a, b)) = t.split_once('d').filter(|(_, b)| !b.is_empty() && b.bytes().all(|c| c.is_ascii_digit())) {
        return pair(if a.trim().is_empty() { 1 } else { number(a)? }, b.parse().ok()?);
    }
    let (n, rest) = match t.rsplit_once(' ') { None => (1, t), Some((a, b)) => match a.rsplit_once(' ') {
        // "two 20 sideddice"
        _ if b.starts_with("sided") => { let (n, d) = a.rsplit_once(' ').map_or(("1", a), |x| x); return pair(number(n)?, number(d)?).filter(|_| matches!(&b[5..], "die" | "dice")) }
        _ => (number(a.strip_suffix(" fair").or(a.strip_suffix(" standard")).unwrap_or(a)).or(["the", "a pair of", "a couple of"].iter().position(|w| *w == a).map(|k| 1 + (k > 0) as i64))?, b),
    } };
    let n = if t == "a dice" { 1 } else { n };
    matches!(rest, "die" | "dice" | "dices").then(|| pair(if t == "dice" { 2 } else { n }, 6))?
}
pub fn dice_said(e: &Expr) -> String {
    match e.args_of("DiceSet") { Some([n, d]) => match (n.as_i64(), d.as_i64()) { (Some(1), Some(6)) => "a die".into(), (Some(n), Some(6)) => format!("{n} dice"), (Some(1), Some(d)) => format!("a die with {d} sides"), (Some(n), Some(d)) => format!("{n} dice with {d} sides"), _ => String::new() }, _ => String::new() }
}

// ---------- cards ----------
/// How many cards of a pack of 52 are of this kind, and its name.
const CARDS: &[(&str, i64)] = &[("ace", 4), ("king", 4), ("queen", 4), ("jack", 4), ("ten", 4), ("nine", 4), ("eight", 4), ("seven", 4), ("six", 4), ("five", 4), ("four", 4), ("three", 4), ("two", 4), ("heart", 13), ("spade", 13), ("club", 13), ("diamond", 13), ("red card", 26), ("black card", 26), ("face card", 12), ("picture card", 12), ("court card", 12), ("red ace", 2), ("black ace", 2), ("red king", 2), ("black king", 2), ("red queen", 2), ("black queen", 2), ("red jack", 2), ("black jack", 2)];
pub fn card(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let t = ["a ", "an ", "the "].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(&t);
    let t = match t { "sixes" => "six".into(), t => t.strip_suffix('s').unwrap_or(t).replace("s of ", " of ") };
    // "7 of hearts", "10"
    let t = match t.split_once(' ').map_or((&t[..], ""), |p| p) { (n, rest) if n.parse::<usize>().is_ok_and(|n| (2..11).contains(&n)) => format!("{} {rest}", NUMBERS[n.parse::<usize>().unwrap_or(0)]).trim().to_string(), _ => t };
    let suits = ["heart", "spade", "club", "diamond"];
    let made = |n: &str, k: i64| Some(Expr::call("CardsOf", vec![s(n), Expr::from(k)]));
    // Two kinds at once are no kind; without this the question would be asked about each
    if t.contains(" and ") && t.split(" and ").all(|w| card(w).is_some()) {
        return made(&t, 0);
    }
    // "a jack or a 10": ranks do not overlap, and neither do suits, but a king may be a heart
    if t.contains(" or ") {
        let v: Vec<Expr> = t.split(" or ").map(card).collect::<Option<_>>()?;
        let many = |e: &Expr| e.args()[1].as_i64().unwrap_or(0);
        let mut names: Vec<String> = v.iter().map(card_said).collect();
        let name = names.join(" or ");
        let ranks = v.iter().all(|e| many(e) == 4) && names.iter().all(|n| !n.contains(' '));
        names.sort();
        names.dedup();
        return if names.len() == v.len() && (ranks || v.iter().all(|e| many(e) == 13)) { made(&name, v.iter().map(many).sum()) } else { None };
    }
    if let Some((a, b)) = t.split_once(" of ") {
        let r = CARDS[..13].iter().find(|c| c.0 == a)?.0;
        return suits.contains(&b).then(|| made(&format!("{r} of {b}s"), 1))?;
    }
    CARDS.iter().find(|c| c.0 == t).and_then(|c| made(c.0, c.1))
}
pub fn is_card(e: &Expr) -> bool {
    matches!(e.args_of("CardsOf"), Some([n, k]) if n.as_str().is_some() && k.as_i64().is_some_and(|k| (0..52).contains(&k)))
}
pub fn card_said(e: &Expr) -> String {
    e.args_of("CardsOf").and_then(|c| c[0].as_str()).unwrap_or("").into()
}
/// The hands of poker with five cards: name, other names, and how many there are of them. The best comes first, and each
/// hand is counted once, at the best that it is.
pub const HANDS: &[(&str, &[&str], i64)] = &[
    ("royal flush", &[], 4), ("straight flush", &[], 36), ("four of a kind", &["quads", "poker", "4 of a kind"], 624), ("full house", &["boat"], 3744), ("flush", &[], 5108), ("straight", &[], 10200),
    ("three of a kind", &["trips", "3 of a kind", "a set"], 54912), ("two pairs", &["two pair", "2 pair", "2 pairs"], 123552), ("one pair", &["pair", "a pair", "1 pair"], 1098240), ("nothing", &["high card", "no pair"], 1302540),
];
pub fn hand(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let t = t.strip_prefix("a ").or(t.strip_prefix("an ")).unwrap_or(&t);
    HANDS.iter().find(|h| h.0 == t || h.1.contains(&t)).map(|h| s(h.0))
}
pub fn hands(name: &str) -> Option<i64> {
    HANDS.iter().find(|h| h.0 == name).map(|h| h.2)
}

// ---------- what is in the bag ----------
pub fn is_bag(e: &Expr) -> bool {
    e.args_of("List").is_some_and(|v| !v.is_empty() && v.len() < 40 && v.iter().all(|r| matches!(r.args_of("Rule"), Some([n, k]) if n.as_str().is_some() && k.as_i64().is_some_and(|k| (0..1_000_000).contains(&k)))))
}
const THINGS: &[&str] = &["marbles", "marble", "balls", "ball", "sweets", "sweet", "candies", "candy", "socks", "sock", "counters", "counter", "beads", "bead", "chips", "chip", "cubes", "cube", "tokens", "token", "tiles", "tile", "pens", "pen", "pencils", "pencil", "ones", "pebbles", "stones", "m&ms", "jelly beans", "discs", "cards"];
/// Words for all there are, which are no sort of thing in a bag.
const WHOLE: &[&str] = &["total", "altogether", "overall", "students", "people", "children", "kids", "pupils", "persons", "players", "items", "things", "objects", "bulbs", "parts", "products", "balls", "cards", "members", "cars"];
fn bare(t: &str) -> &str {
    let t = t.trim();
    THINGS.iter().find_map(|w| t.strip_suffix(w)).map_or(t, str::trim)
}
/// "3 red and 5 blue marbles".
pub fn bag(t: &str) -> Option<Expr> {
    // "5 red 3 blue 2 green" has no commas, and every number begins something new
    let t = fold(t.trim()).split_whitespace().enumerate().map(|(k, w)| if k > 0 && w.bytes().all(|b| b.is_ascii_digit()) { format!(", {w}") } else { format!(" {w}") }).collect::<String>().replace(" and,", ",").replace(",,", ",").replace(" ,", ",");
    let t = t.trim();
    let mut v: Vec<(String, i64)> = vec![];
    for p in t.replace(", and ", ",").replace(" and ", ",").split(',') {
        let (n, w) = p.trim().split_once(' ')?;
        let w = bare(w);
        if w.is_empty() || w.contains(' ') || !w.chars().all(|c| c.is_alphabetic() || c == '-') || v.iter().any(|x| x.0 == w) { return None }
        v.push((w.into(), number(n)?));
    }
    // "20 bulbs, 4 defective" and "12 students, 5 girls" are a whole and a part of it; "12 boys and 8 girls" are two parts
    let many = v.iter().filter(|x| x.0.ends_with('s')).count();
    if many > 0 && (many < v.len() || !t.contains(" and ")) || v.iter().any(|x| WHOLE.contains(&x.0.as_str())) { return None }
    (v.len() > 1).then(|| list(v.into_iter().map(|(w, n)| rule(&w, Expr::from(n))).collect()))
}
pub fn bag_said(e: &Expr) -> String {
    let v: Vec<String> = e.args().iter().filter_map(|r| r.args_of("Rule")).map(|r| format!("{} {}", r[1], r[0].as_str().unwrap_or(""))).collect();
    v.join(" and ")
}
/// "both red", "2 red", "at least one red", "one of each", "the same colour", "all blue", "one red and one blue".
pub fn drawn(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let t = ["getting ", "get ", "that they are ", "they are ", "are ", "drawing ", "picking ", "to be "].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(&t);
    match t {
        "one of each" | "one of each colour" | "one of each color" | "different colours" | "different colors" | "all different" | "a different colour" | "of different colours" | "both different" => return Some(s("different")),
        "the same colour" | "the same color" | "same colour" | "same color" | "of the same colour" | "of the same color" | "a matching pair" | "matching" | "both the same colour" | "both the same color" | "all the same colour" | "all the same color" | "a pair" => return Some(s("same")),
        _ => {}
    }
    let mut v = vec![];
    for p in t.replace(", and ", ",").replace(" and ", ",").split(',') {
        let p = bare(p.trim().trim_end_matches(" one"));
        let (n, w) = match p.rsplit_once(' ') { Some((a, b)) => (a.trim_end_matches(" are").trim_end_matches(" is"), b), None => ("1", p) };
        // "Red" alone is a red one at least
        let n = if n == "1" && !p.contains(' ') { "a" } else { n };
        let n = match n { "both" => between(2, Some(2)), "all" | "they are all" => s("all"), "neither" | "none" | "no" => between(0, Some(0)), _ => count(n)? };
        if !w.chars().all(|c| c.is_alphabetic() || c == '-') || number(w).is_some() || w.len() < 3 || ["one", "each", "dice", "die", "coin", "coins", "heads", "tails", "head", "tail"].contains(&w) { return None }
        v.push(rule(w, n));
    }
    Some(list(v))
}
pub fn is_drawn(e: &Expr) -> bool {
    matches!(e.as_str(), Some("same" | "different")) || e.args_of("List").is_some_and(|v| !v.is_empty() && v.iter().all(|r| matches!(r.args_of("Rule"), Some([n, k]) if n.as_str().is_some() && is_count(k))))
}
pub fn drawn_said(e: &Expr) -> String {
    match e.as_str() { Some("same") => "all of one colour".into(), Some(_) => "all of different colours".into(), None => e.args().iter().filter_map(|r| r.args_of("Rule")).map(|r| format!("{} {}", count_said(&r[1]), r[0].as_str().unwrap_or(""))).collect::<Vec<_>>().join(" and ") }
}

/// "the first", "2nd", "last": the place in a row of draws; 0 is the last.
pub fn place(t: &str) -> Option<Expr> {
    const NTH: [&str; 11] = ["last", "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth"];
    let t = fold(t.trim());
    let t = t.strip_prefix("the ").unwrap_or(&t);
    let digits = ["st", "nd", "rd", "th"].iter().find_map(|e| t.strip_suffix(e)).and_then(|n| n.parse::<i64>().ok()).filter(|n| (1..=1000).contains(n));
    NTH.iter().position(|n| *n == t).map(|k| k as i64).or(digits).map(Expr::from)
}
pub fn place_said(e: &Expr) -> String {
    match e.as_i64() { Some(0) => "last".into(), Some(n) => format!("{n}{}", match (n % 10, n % 100) { (_, 11..=13) => "th", (1, _) => "st", (2, _) => "nd", (3, _) => "rd", _ => "th" }), None => e.to_string() }
}
/// One word for a colour or a sort of thing.
pub fn colour(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let t = bare(t.strip_prefix("a ").or(t.strip_prefix("an ")).unwrap_or(&t));
    (t.len() > 2 && t.chars().all(char::is_alphabetic) && number(t).is_none()).then(|| s(t))
}
/// The bets of roulette and how many of the numbers win with them. A second zero is one more number that loses.
const BETS: &[(&str, &[&str], i64)] = &[
    ("red", &["reds"], 18), ("black", &["blacks"], 18), ("even", &["even number", "even numbers"], 18), ("odd", &["odd number", "odd numbers"], 18), ("a dozen", &["dozen", "first dozen", "a column"], 12),
    ("one number", &["a single number", "single number", "a number", "one single number", "straight up"], 1),
];
pub fn bet(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let one = t.strip_prefix("number ").and_then(|n| n.parse::<i64>().ok()).is_some_and(|n| (0..37).contains(&n));
    BETS.iter().find(|b| b.0 == t || b.1.contains(&&t[..]) || one && b.2 == 1).map(|b| s(b.0))
}
pub fn bet_wins(e: &Expr) -> Option<i64> {
    BETS.iter().find(|b| e.as_str() == Some(b.0)).map(|b| b.2)
}
pub fn wheel_said(e: &Expr) -> String {
    if e.as_i64() == Some(38) { "american".into() } else { "european".into() }
}
pub fn wheel(t: &str) -> Option<Expr> {
    match &fold(t.trim())[..] { "european" | "french" | "single zero" => Some(Expr::from(37)), "american" | "double zero" => Some(Expr::from(38)), _ => None }
}
/// "3 to 1", "5/2", "11:4": how much is won for how much.
pub fn odds(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let (a, b) = [" to ", "/", ":", "-"].iter().find_map(|w| t.split_once(w))?;
    Some(Expr::ints(vec![number(a)?, number(b)?])).filter(is_odds)
}
pub fn is_odds(e: &Expr) -> bool {
    matches!(e.args_of("List"), Some([a, b]) if [a, b].iter().all(|x| x.as_i64().is_some_and(|n| (1..=1_000_000).contains(&n))))
}
pub fn odds_said(e: &Expr) -> String {
    format!("{} to {}", e.args()[0], e.args()[1])
}
/// The money of a bet. Pounds are money here, and no weight.
pub fn stake(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let (n, u) = [("£", "GBP"), ("$", "$"), ("€", "EUR")].iter().find_map(|(w, u)| Some((t.strip_prefix(w)?, *u)))
        .or_else(|| [("pounds", "GBP"), ("pound", "GBP"), ("quid", "GBP"), ("dollars", "$"), ("dollar", "$"), ("euros", "EUR"), ("euro", "EUR"), ("£", "GBP"), ("€", "EUR")].iter().find_map(|(w, u)| Some((t.strip_suffix(w)?, *u)))).unwrap_or((&t, ""));
    let v = Expr::rat(unit::number(n.trim()).filter(|n| !n.is_neg())?);
    Some(if u.is_empty() { v } else { unit::quantity(v, u) })
}
pub fn is_stake(e: &Expr) -> bool {
    money(e).is_some()
}
pub fn money(e: &Expr) -> Option<(Rat, String)> {
    let (v, u) = match e.args_of("Quantity") { Some([v, u]) => (v, u.as_str().filter(|u| ["GBP", "$", "EUR"].contains(u))?), _ => (e, "") };
    v.as_rat().filter(|r| !r.is_neg()).map(|r| (r, u.into()))
}
/// What is known about two children: "at least one", "the older".
pub fn child(t: &str) -> Option<Expr> {
    match &fold(t.trim())[..] {
        "at least one" | "at least one of them" | "one of them" | "one" | "at least 1" | "one child" => Some(s("at least one")),
        "the older" | "the older one" | "the eldest" | "the oldest" | "the elder" | "the first" | "the older child" | "the younger" | "the younger one" | "the youngest" | "the first child" => Some(s("a certain one")),
        _ => None,
    }
}
pub fn is_child(e: &Expr) -> bool {
    matches!(e.as_str(), Some("at least one" | "a certain one"))
}

// ---------- a stretch of numbers ----------
/// "above 130", "between 85 and 115", "P(X > 130)": `{130, Infinity}`.
pub fn stretch(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let t = t.strip_prefix("p(").and_then(|t| t.strip_suffix(')')).map_or(&t[..], str::trim);
    let t = t.strip_prefix("x ").or(t.strip_prefix('x').filter(|r| r.starts_with(['<', '>']))).unwrap_or(t).trim();
    let n = |t: &str| unit::typed(t.trim()).or_else(|| unit::read(t)).filter(|e| real(e).is_some());
    let pair = |a: Expr, b: Expr| list(vec![a, b]);
    let end = |all: &[&str]| all.iter().find_map(|w| n(t.strip_suffix(w)?));
    if let Some((a, b)) = t.split_once(" and ").filter(|_| !t.starts_with("between ")) {
        let (Some(a), Some(b)) = (stretch(a), stretch(b)) else { return None };
        let up = |e: &Expr| e.args()[1].is_sym("Infinity");
        return match (up(&a), up(&b)) { (true, false) => Some(pair(a.args()[0].clone(), b.args()[1].clone())), (false, true) => Some(pair(b.args()[0].clone(), a.args()[1].clone())), _ => None }.filter(is_stretch);
    }
    if let Some((a, b)) = t.strip_prefix("between ").and_then(|r| r.split_once(" and ")).or_else(|| t.strip_prefix("from ").and_then(|r| r.split_once(" to "))) {
        return Some(pair(n(a)?, n(b)?)).filter(is_stretch);
    }
    if let Some((a, b)) = t.replace("<=", "<").split_once("<x<").or(t.replace("<=", "<").replace(' ', "").split_once("<x<")) {
        return Some(pair(n(a)?, n(b)?)).filter(is_stretch);
    }
    let up = [OVER, LEAST, &["taller than", "heavier than", "longer than", "after", "exceeding"][..]].iter().find_map(|w| n(after(t, w)?)).or(end(&[" or more", " or higher", " or above", " or over"]));
    let down = [UNDER, MOST, &["shorter than", "lighter than", "before"][..]].iter().find_map(|w| n(after(t, w)?)).or(end(&[" or less", " or lower", " or below", " or under"]));
    match (up, down) { (Some(a), _) => Some(pair(a, Expr::sym("Infinity"))), (_, Some(b)) => Some(pair(Expr::call("Times", vec![Expr::from(-1), Expr::sym("Infinity")]), b)), _ => None }
}
/// A number and its unit, which is empty for a plain one.
pub fn real(e: &Expr) -> Option<(f64, &str)> {
    let (v, u) = match e.args_of("Quantity") { Some([v, u]) => (v, u.as_str()?), _ => (e, "") };
    v.as_real().or(v.as_rat().map(|r| r.to_f64())).filter(|x| x.is_finite()).map(|x| (x, u))
}
pub fn ends(e: &Expr) -> Option<(f64, f64)> {
    let [a, b] = e.args_of("List")? else { return None };
    let x = |e: &Expr, inf: f64| real(e).map(|v| v.0).or(e.to_string().contains("Infinity").then_some(inf));
    let minus = a.head_name() == Some("Times") || a.to_string().contains("Infinity");
    Some((if minus { f64::NEG_INFINITY } else { x(a, f64::NEG_INFINITY)? }, x(b, f64::INFINITY)?))
}
pub fn is_stretch(e: &Expr) -> bool {
    ends(e).is_some_and(|(a, b)| a < b) && { let mut u = e.args().iter().filter_map(real).map(|v| v.1); let first = u.next(); first.is_some() && u.all(|u| Some(u) == first) }
}
pub fn stretch_said(e: &Expr) -> String {
    let u = e.args().iter().filter_map(real).map(|v| v.1).next().filter(|u| !u.is_empty()).map(|u| format!(" {u}")).unwrap_or_default();
    match ends(e) { Some((a, b)) if a.is_infinite() => format!("below {b}{u}"), Some((a, b)) if b.is_infinite() => format!("above {a}{u}"), Some((a, b)) => format!("between {a} and {b}{u}"), None => e.to_string() }
}
// ---------- cards in a row, and being sure ----------
/// "a king then a queen", "two aces in a row", "a red card, then a black card". The order has to be said.
pub fn row(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let one = |w: &str| card(w.trim().trim_start_matches("drawing ").trim_start_matches("then ")).and_then(|e| e.args().first().cloned());
    for end in [" in a row", " in succession", " one after the other", " back to back", " consecutively", " in consecutive draws", " in two draws"] {
        let Some(w) = t.strip_suffix(end) else { continue };
        let (n, w) = w.trim().split_once(' ')?;
        let n = number(n).filter(|n| (2..=8).contains(n))?;
        return Some(list(vec![one(w)?; n as usize]));
    }
    let t = t.replace(" and then ", " then ").replace(" followed by ", " then ").replace(", then ", " then ");
    let v: Vec<Expr> = t.split(" then ").map(one).collect::<Option<_>>()?;
    (2..=8).contains(&v.len()).then(|| list(v))
}
pub fn is_row(e: &Expr) -> bool {
    e.args_of("List").is_some_and(|v| v.len() > 1 && v.iter().all(|t| t.as_str().is_some_and(|t| card(t).is_some())))
}
pub fn row_said(e: &Expr) -> String {
    e.args().iter().filter_map(Expr::as_str).collect::<Vec<_>>().join(", then ")
}
/// "a pair", "3 of the same colour", "2 red", "one of each".
pub fn sure(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let t = t.strip_prefix("getting ").or(t.strip_prefix("having ")).or(t.strip_prefix("at least ")).unwrap_or(&t);
    let of = |w: &str, k: i64| Some(list(vec![s(w), Expr::from(k)]));
    match t {
        "a pair" | "a matching pair" | "one pair" | "one matching pair" | "a pair of socks" | "a pair of the same colour" | "a pair of the same color" | "a match" | "a matching pair of socks" => return of("same", 2),
        "one of each" | "one of each colour" | "one of each color" | "one of every colour" | "one of every color" | "all colours" | "all colors" => return Some(s("different")),
        _ => {}
    }
    for end in [" of the same colour", " of the same color", " of one colour", " of one color", " the same colour", " the same color", " matching", " of a kind"] {
        if let Some(n) = t.strip_suffix(end) { return number(bare(n)).filter(|n| (2..1_000_000).contains(n)).and_then(|n| of("same", n)) }
    }
    let t = t.trim_end_matches(" one").trim_end_matches(" ones");
    let (n, w) = t.split_once(' ')?;
    let n = if matches!(n, "a" | "an") { 1 } else { number(n)? };
    let w = bare(w);
    ((1..1_000_000).contains(&n) && w.len() > 2 && w.chars().all(char::is_alphabetic) && number(w).is_none() && !["pair", "pairs", "same"].contains(&w)).then(|| of(w, n))?
}
pub fn is_sure(e: &Expr) -> bool {
    e.as_str() == Some("different") || matches!(e.args_of("List"), Some([w, k]) if w.as_str().is_some() && k.as_i64().is_some_and(|k| k > 0))
}
pub fn sure_said(e: &Expr) -> String {
    match e.args_of("List") { Some([w, k]) if w.as_str() == Some("same") => if k.as_i64() == Some(2) { "a pair".into() } else { format!("{k} of the same colour") }, Some([w, k]) => format!("{k} {}", w.as_str().unwrap_or("")), _ => "one of each".into() }
}
