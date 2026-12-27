//! From words to grams: "2 large eggs and a slice of bread", "chicken breast 200g", "1 1/2 cups of chopped onion".
use crate::data::{find, near, stem, Food};
use quod_area::fold;

pub struct Item {
    pub food: &'static Food,
    pub grams: f64,
    /// How the grams were found: "2 x large, 50 g each".
    pub how: String,
    /// Nobody said how much.
    pub open: bool,
}
pub enum Bad {
    /// No food with this name.
    Food(String),
    /// The food is known, the amount is not.
    Amount(String),
    /// These words are not about food at all.
    Not,
}
type Got<T> = Result<T, Bad>;

/// Millilitres of the American household measures, which is what the USDA weighed.
pub const CUP: f64 = 236.5882365;
const WEIGHTS: &[(&str, f64)] = &[("g gram gramme gm gr", 1.0), ("kg kilo kilogram", 1000.0), ("mg milligram", 0.001), ("oz ounce", 28.349523125), ("lb pound", 453.59237)];
const VOLUMES: &[(&str, f64, &str)] = &[
    ("ml milliliter millilitre cc", 1.0, "ml"), ("cl centiliter centilitre", 10.0, "cl"), ("dl deciliter decilitre", 100.0, "dl"), ("l liter litre", 1000.0, "l"), ("cup mug c", CUP, "cup"), ("tbsp tablespoon tbs tbl", CUP / 16.0, "tbsp"),
    ("tsp teaspoon", CUP / 48.0, "tsp"), ("floz", CUP / 8.0, "fl oz"), ("pint pt", CUP * 2.0, "US pint"), ("quart qt", CUP * 4.0, "US quart"), ("gallon gal", CUP * 16.0, "US gallon"), ("metriccup", 250.0, "metric cup"), ("shot", CUP / 8.0 * 1.5, "shot of 1.5 US fl oz"),
];
const NUMBERS: &[(&str, f64)] = &[("one", 1.0), ("two", 2.0), ("three", 3.0), ("four", 4.0), ("five", 5.0), ("six", 6.0), ("seven", 7.0), ("eight", 8.0), ("nine", 9.0), ("ten", 10.0), ("eleven", 11.0), ("twelve", 12.0), ("fifteen", 15.0), ("twenty", 20.0), ("hundred", 100.0),
    ("a", 1.0), ("an", 1.0), ("half", 0.5), ("quarter", 0.25), ("third", 1.0 / 3.0), ("dozen", 12.0), ("couple", 2.0)];
const SIZES: &[&str] = &["small", "medium", "large", "extra", "jumbo", "mini", "thin", "thick", "regular"];
/// What a cook does to a food before measuring it. It chooses among the portions and is not part of the name.
const WAYS: &[&str] = &["chopped", "sliced", "diced", "shredded", "grated", "cubed", "cube", "crumbled", "melted", "packed", "sifted", "unsifted", "pureed", "halved", "half", "crushed", "ground", "whole", "minced", "mashed", "fresh", "ripe", "peeled", "plain", "pitted", "unpacked", "level", "drained", "average", "normal"];
/// Things that are made whole and eaten in parts.
const WHOLE: &[&str] = &["pizza", "pie", "cake", "quiche", "lasagna", "loaf"];
/// Measures without a size of their own.
const VAGUE: &[&str] = &["bowl", "plate", "handful", "bit", "some", "lot", "bunch", "portion", "serving", "helping", "glass", "bottle", "bag", "pack", "packet", "box", "jar", "tin", "tub", "scoop", "spoon", "spoonful", "basket", "tray", "pot"];

pub fn word_is(list: &str, w: &str) -> bool {
    list.split(' ').any(|x| x == w)
}
pub fn weight(w: &str) -> Option<f64> {
    WEIGHTS.iter().find(|(n, _)| word_is(n, w)).map(|x| x.1)
}
pub fn volume(w: &str) -> Option<(f64, &'static str)> {
    VOLUMES.iter().find(|(n, ..)| word_is(n, w)).map(|x| (x.1, x.2))
}

/// Words, numbers and separators. "200g" falls apart, "7up" and "2% milk" do not.
pub fn words(t: &str) -> Vec<String> {
    let mut t = fold(t).replace(['\'', '\u{2019}', '?', '!', '"'], "");
    for (a, b) in [("\u{bd}", " 1/2"), ("\u{bc}", " 1/4"), ("\u{be}", " 3/4"), ("\u{2153}", " 1/3"), ("\u{2154}", " 2/3"), ("fluid ounces", "floz"), ("fluid ounce", "floz"), ("fl. oz.", "floz"), ("fl oz", "floz"), ("fl.oz", "floz"), ("metric cups", "metriccup"), ("metric cup", "metriccup"), ("m&m", "m and m"), ("+", ","), ("&", ","), (";", ","), ("\n", ","), ("(", " "), (")", " "), ("-", " "), ("\u{d7}", " x ")] {
        t = t.replace(a, b);
    }
    let c: Vec<char> = t.chars().collect();
    let mut out: Vec<String> = vec![];
    let mut w = String::new();
    for (i, &ch) in c.iter().enumerate() {
        let digit = |k: usize| c.get(k).is_some_and(|x| x.is_ascii_digit());
        if ch == ',' && i > 0 && digit(i - 1) && digit(i + 1) && digit(i + 2) && digit(i + 3) && !digit(i + 4) {
            continue; // 1,000
        }
        let inside = ch.is_alphanumeric() || ch == '%' || (ch == '.' || ch == '/') && i > 0 && digit(i - 1) && digit(i + 1);
        if inside { w.push(ch) }
        if !inside || i + 1 == c.len() {
            if !w.is_empty() {
                let cut = w.find(|x: char| !x.is_ascii_digit() && x != '.' && x != '/').unwrap_or(w.len());
                let unit = stem(&w[cut..]);
                if cut > 0 && cut < w.len() && (weight(&unit).is_some() || volume(&unit).is_some()) {
                    out.push(w[..cut].into());
                    out.push(unit);
                } else {
                    out.push(std::mem::take(&mut w));
                }
                w.clear();
            }
            if ch == ',' { out.push(",".into()) }
        }
    }
    out
}
fn number(w: &str) -> Option<f64> {
    if let Some((a, b)) = w.split_once('/') {
        let (a, b) = (a.parse::<f64>().ok()?, b.parse::<f64>().ok()?);
        return (b > 0.0).then_some(a / b);
    }
    w.starts_with(|c: char| c.is_ascii_digit()).then(|| w.parse().ok()).flatten()
}
/// A count at the beginning and how many words it took: 2, 1 1/2, half a, a dozen, two and a half.
pub fn count(w: &[String]) -> Option<(f64, usize)> {
    let word = |k: usize| w.get(k).map(|x| x.as_str());
    let named = |k: usize| word(k).and_then(|x| NUMBERS.iter().find(|n| n.0 == x)).map(|n| n.1);
    let (mut n, mut used) = match number(word(0)?) {
        Some(x) => (x, 1),
        None => (named(0)?, 1),
    };
    if n.fract() == 0.0 && word(1).is_some_and(|x| x.contains('/')) {
        n += number(word(1)?)?;
        used = 2;
    } else if word(used) == Some("and") && word(used + 1) == Some("a") && matches!(word(used + 2), Some("half" | "quarter" | "third")) {
        n += named(used + 2)?;
        used += 3;
    }
    // half a cup, a half cup, two dozen, a couple of
    if matches!(word(0), Some("half" | "quarter" | "third")) && matches!(word(1), Some("a" | "an")) {
        used = 2;
    } else if let Some(x) = named(used).filter(|x| *x < 1.0 || matches!(word(used), Some("dozen" | "couple" | "hundred"))) {
        // "2 half breasts" would be another thing than 2 times a half
        if word(0) == Some("a") || matches!(word(used), Some("dozen" | "hundred")) {
            n *= x;
            used += 1;
        }
    }
    if word(used) == Some("x") { used += 1 }
    if word(used) == Some("of") { used += 1 }
    Some((n, used))
}

fn head(label: &str) -> String {
    stem(label.trim_start_matches('*').trim_start_matches("each ").split([' ', ',', '(']).next().unwrap_or(""))
}
fn label_words(label: &str) -> Vec<String> {
    label.trim_start_matches('*').split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(stem).collect()
}
/// The portion that fits a unit ("slice"), sizes ("large") and ways ("chopped") best.
fn pick(food: &'static Food, unit: Option<&str>, sizes: &[&str], ways: &[&str]) -> Option<(&'static str, f64)> {
    let mut best: Option<(i32, &'static str, f64)> = None;
    for (label, g) in food.portions() {
        let (h, w) = (head(label), label_words(label));
        let has = |x: &str| w.iter().any(|y| *y == stem(x));
        let mut score = match unit {
            Some(u) if h == u => 40,
            Some(u) if w.iter().any(|x| x == u) && !["cup", "tbsp", "tsp"].contains(&h.as_str()) => 20,
            Some(_) => continue,
            None if label.starts_with('*') => 30,
            None if sizes.iter().any(|s| has(s)) && !["cup", "tbsp", "tsp", "slice"].contains(&h.as_str()) => 20,
            None => continue,
        };
        for s in ["small", "medium", "large", "extra", "jumbo", "mini", "thin", "thick"] {
            score += match (sizes.contains(&s), has(s)) { (true, true) => 15, (true, false) => -1, (false, true) if s != "medium" => -6, _ => 0 };
        }
        score += ways.iter().map(|x| if has(x) { 8 } else { 0 }).sum::<i32>();
        if best.is_none_or(|b| score > b.0) { best = Some((score, label, g)) }
    }
    best.map(|(_, l, g)| (l.trim_start_matches('*'), g))
}
/// Grams of one millilitre, from the cup or the spoon the USDA weighed.
pub fn density(food: &'static Food, ways: &[&str]) -> Option<(f64, &'static str)> {
    [("cup", CUP), ("floz", CUP / 8.0), ("tbsp", CUP / 16.0), ("tsp", CUP / 48.0)].into_iter().find_map(|(u, ml)| pick(food, Some(u), &[], ways).filter(|p| head(p.0) == u).map(|(l, g)| (g / ml, l)))
}
/// A piece of the food: the grams of one clove, stick or slice.
pub fn piece(food: &'static Food, unit: &str) -> Option<(&'static str, f64)> {
    pick(food, Some(unit), &[], &[])
}
/// Numbers in a sentence: four digits at most.
pub fn plain(x: f64) -> String {
    let x = round(x, 4);
    format!("{x}")
}
pub fn round(x: f64, digits: i32) -> f64 {
    if x == 0.0 { return 0.0 }
    let places = (digits - 1 - x.abs().log10().floor() as i32).max(0);
    let p = 10f64.powi(places);
    (x * p).round() / p
}

fn food_of(w: &[&str]) -> Option<(&'static Food, Vec<&'static str>)> {
    if w.is_empty() { return None }
    if let Some(f) = find(&w.join(" ")) { return Some((f, vec![])) }
    let ways: Vec<&'static str> = WAYS.iter().copied().filter(|x| w.contains(x)).collect();
    let rest: Vec<&str> = w.iter().copied().filter(|x| !WAYS.contains(x)).collect();
    if rest.len() == w.len() || rest.is_empty() { return None }
    find(&rest.join(" ")).map(|f| (f, ways))
}

fn one(w: &[String], lone: bool) -> Got<Item> {
    let mut w: Vec<String> = w.iter().filter(|x| *x != ",").cloned().collect();
    // Notes put the amount last: banana 100 g, eggs 2.
    if number(w.first().map_or("", |x| x)).is_none() {
        if let Some(i) = (1..w.len()).find(|&i| number(&w[i]).is_some() && w.len() - i <= 3 && count(&w[i..]).is_some_and(|(_, u)| i + u == w.len() || i + u + 1 == w.len())) {
            if find(&w.join(" ")).is_none() { w.rotate_left(i) }
        }
    }
    while w.first().is_some_and(|x| ["the", "my", "of", "about", "some", "any", "approximately", "exactly", "only", "just"].contains(&x.as_str())) { w.remove(0); }
    let whole: Vec<&str> = w.iter().map(|x| x.as_str()).collect();
    if whole.is_empty() { return Err(Bad::Not) }
    if let Some(food) = find(&whole.join(" ")) { return measured(food, None, None, &[], &[], lone) }
    let (n, used) = count(&w).map_or((None, 0), |(n, u)| (Some(n), u));
    let mut rest: Vec<String> = w[used..].iter().filter(|x| *x != "sized" && *x != "size").cloned().collect();
    let mut sizes: Vec<&'static str> = vec![];
    // "extra virgin olive oil" and "big mac" are names
    let named = |r: &[String]| food_of(&r.iter().map(|x| x.as_str()).collect::<Vec<_>>());
    if !(0..rest.len()).any(|k| (k == 0 || rest[k] == "big" || SIZES.contains(&rest[k].as_str())) && named(&rest[k..]).is_some()) {
        rest.iter_mut().filter(|x| *x == "big").for_each(|x| *x = "large".into());
        rest.retain(|x| SIZES.iter().find(|s| *s == x).map(|s| sizes.push(s)).is_none());
    }
    if rest.is_empty() { return Err(Bad::Not) }
    if let Some((food, ways)) = named(&rest) { return measured(food, n, None, &sizes, &ways, lone) }
    let unit = stem(&rest[0]);
    let after = &rest[if rest.get(1).is_some_and(|x| x == "of") { 2 } else { 1 }.min(rest.len())..];
    let after: Vec<String> = after.iter().skip_while(|x| ["the", "a"].contains(&x.as_str())).cloned().collect();
    let known = weight(&unit).is_some() || volume(&unit).is_some() || VAGUE.contains(&unit.as_str());
    match named(&after) {
        Some((food, ways)) if known || piece(food, &unit).is_some() => return measured(food, n, Some(&unit), &sizes, &ways, lone),
        // 2 slices of apple pie: the table has pieces
        Some((food, ways)) if ["slice", "piece"].contains(&unit.as_str()) => return measured(food, n, Some(&unit), &sizes, &ways, lone),
        _ => {}
    }
    // apple slices, bread slice
    if let [front @ .., last] = &rest[..] {
        let last = stem(last);
        if let Some((food, ways)) = named(front) {
            if piece(food, &last).is_some() { return measured(food, n, Some(&last), &sizes, &ways, lone) }
        }
    }
    let name = if known && !after.is_empty() { after.join(" ") } else { rest.join(" ") };
    Err(if known && after.is_empty() { Bad::Not } else { Bad::Food(name) })
}

fn measured(food: &'static Food, n: Option<f64>, unit: Option<&str>, sizes: &[&str], ways: &[&str], lone: bool) -> Got<Item> {
    let c = n.unwrap_or(1.0);
    let item = |grams: f64, how: String, open: bool| Ok(Item { food, grams, how, open });
    let times = if c == 1.0 { String::new() } else { format!("{} \u{d7} ", plain(c)) };
    if c <= 0.0 || c > 1e6 { return Err(Bad::Amount("The amount has to be above 0, and not more than a million".into())) }
    let Some(u) = unit else {
        return match pick(food, None, sizes, ways) {
            // "3 garlic" are not 3 cloves. And the reader drops an "a": "a pizza" arrives as "pizza", and it is not a slice of one
            Some((label, _)) if ["slice", "wedge", "clove"].contains(&head(label).as_str()) && (n.is_some() || WHOLE.iter().any(|w| food.name().ends_with(w))) || head(label) == "piece" && WHOLE.iter().any(|w| food.name().ends_with(w)) => Err(Bad::Amount(format!("How much {}? Say it in grams{}", food.name(), offers(food)))),
            Some((label, g)) => item(c * g, format!("{times}{}, {} g{}", tidy(label), plain(g), if c == 1.0 { "" } else { " each" }), n.is_none()),
            None if n.is_none() && lone => item(100.0, "100 g, as no amount was given".into(), true),
            None => Err(Bad::Amount(format!("How much {}? The table has no weight for one of it; say it in grams{}", food.name(), offers(food)))),
        };
    };
    if let Some(g) = weight(u) { return item(c * g, format!("{} {}", plain(c), if u.starts_with('g') { "g" } else { u }), false) }
    if let Some((g_label, g)) = (!matches!(u, "ml" | "l" | "metriccup" | "shot")).then(|| pick(food, Some(u), sizes, ways)).flatten() {
        return item(c * g, format!("{times}{}, {} g{}", tidy(g_label), plain(g), if c == 1.0 { "" } else { " each" }), false);
    }
    let wine = food.usda.contains("wine, table") || food.usda.contains("wine, rose");
    let vol = match u {
        "glass" if wine => Some((CUP / 8.0 * 5.0, "glass of 5 US fl oz")),
        "bottle" if wine => Some((750.0, "bottle of 750 ml")),
        "glass" => Some((CUP, "glass of 8 US fl oz")).filter(|_| matches!(food.group, 1 | 9 | 11 | 14 | 16) && density(food, &[]).is_some_and(|d| d.0 > 0.9)),
        _ => volume(u),
    };
    if let Some((ml, name)) = vol {
        return match density(food, ways) {
            Some((d, label)) => item(c * ml * d, format!("{times}{name}, weighed by {} = {} g", tidy(label), plain(d * if label.starts_with("cup") { CUP } else if label.starts_with("floz") { CUP / 8.0 } else if label.starts_with("tbsp") { CUP / 16.0 } else { CUP / 48.0 })), false),
            None => Err(Bad::Amount(format!("The table has no weight of a cup or a spoon of {}; say it in grams{}", food.name(), offers(food)))),
        };
    }
    if matches!(u, "slice" | "piece") {
        if let Some((label, g)) = pick(food, None, sizes, ways) {
            if food.portions().any(|(l, _)| l.starts_with('*') && ["piece", "slice"].contains(&head(l).as_str())) {
                return item(c * g, format!("{times}{}, {} g{}", tidy(label), plain(g), if c == 1.0 { "" } else { " each" }), false);
            }
        }
    }
    Err(Bad::Amount(format!("A {u} of {} has no fixed size; say it in grams{}", food.name(), offers(food))))
}
fn tidy(label: &str) -> String {
    label.trim_start_matches("each ").replace("floz", "fl oz").replace(", ns as to florida or california", "").replace("nlea ", "")
}
fn offers(food: &'static Food) -> String {
    let v: Vec<String> = food.portions().take(4).map(|(l, _)| format!("\u{201c}{}\u{201d}", tidy(l.trim_start_matches('*')))).collect();
    if v.is_empty() { String::new() } else { format!(", or as {}", v.join(", ")) }
}

/// A list of foods with amounts. The longest front that is one thing comes first, so "mac and cheese" stays together.
pub fn read(t: &str) -> Got<Vec<Item>> {
    // "-2 apples" is not 2 apples; "sugar-free" and "7-up" are names
    if format!(" {t}").replace('\u{2212}', "-").as_bytes().windows(3).any(|b| b[0] == b' ' && b[1] == b'-' && b[2].is_ascii_digit()) {
        return Err(Bad::Amount("The amount has to be above 0".into()));
    }
    // "5 + 3 apples" is a sum and no list of two foods
    let sum = t.match_indices('+').any(|(k, _)| t[..k].trim_end().ends_with(|c: char| c.is_ascii_digit()) && t[k + 1..].trim_start().starts_with(|c: char| c.is_ascii_digit()));
    let w = words(t);
    if sum || w.is_empty() || w.len() > 200 { return Err(Bad::Not) }
    parts(&w, true)
}
fn is_cut(w: &str) -> bool {
    matches!(w, "," | "and" | "with" | "plus")
}
fn parts(w: &[String], lone: bool) -> Got<Vec<Item>> {
    let cuts: Vec<usize> = std::iter::once(w.len()).chain((1..w.len()).rev().filter(|&i| is_cut(&w[i]))).collect();
    let mut bad = Bad::Not;
    for &c in &cuts {
        match one(&w[..c], lone && c == w.len()) {
            Ok(x) if c == w.len() => return Ok(vec![x]),
            Ok(x) => {
                let next = (c..w.len()).find(|&i| !is_cut(&w[i]));
                let Some(next) = next else { return Ok(vec![x]) };
                return parts(&w[next..], false).map(|mut r| { r.insert(0, x); r });
            }
            // The shortest front tells best what is wrong.
            Err(Bad::Not) => {}
            Err(e) => bad = e,
        }
    }
    Err(bad)
}
/// The sentence for a food that is not in the table.
pub fn unknown(name: &str) -> String {
    let n = near(name);
    let tail = if n.is_empty() { String::new() } else { format!("; it has {}", n.iter().map(|x| format!("\u{201c}{x}\u{201d}")).collect::<Vec<_>>().join(", ")) };
    format!("The table has no food called \u{201c}{name}\u{201d}{tail}")
}
