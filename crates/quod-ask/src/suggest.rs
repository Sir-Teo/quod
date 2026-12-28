//! When nothing could answer: what was not understood, and questions close to it that do work.
use crate::page::{Link, Problem};
use crate::words::{known, meant, tidy};
use crate::{read, Brain, Context};

/// Questions that work, one for each thing these readers can do. A test asks every one of them.
pub const EXAMPLES: &[&str] = &[
    "12.5 x 8", "what is 15% of 80", "2^100", "3/4 + 5/6", "round 3.14159 to 2 decimals", "0.375 as a fraction", "1/7 as a decimal", "3/8 as a percentage", "17/5 as a mixed number", "0.00045 in scientific notation", "which is bigger 3/4 or 2/3",
    "is 97 prime", "prime factorization of 360", "factors of 36", "gcd of 48 and 36", "lcm of 4 and 6", "is 91 divisible by 7", "number of digits of 2^1000", "last digit of 7^100", "zeros at the end of 100!", "primes between 10 and 50", "10th prime number", "255 in binary", "2024 in roman numerals", "1234 in words", "17 mod 5",
    "20!", "10 choose 3", "fibonacci number 30", "1+2+3+...+100", "2, 5, 8, 11 next term", "nth term of 1, 4, 9, 16",
    "solve x^2 - 5x + 6 = 0", "solve 2x + 3 = 7 step by step", "solve x + y = 5, x - y = 1", "solve x^2 > 4", "factor x^2 + 2x + 1", "expand (x + 1)^3", "simplify (x^2 - 1)/(x - 1)", "complete the square x^2 + 6x + 2", "vertex of x^2 - 4x + 1", "discriminant of x^2 + 3x + 5", "if x = 3 what is 2x^2 - 5",
    "inverse function of 2x + 1", "domain of sqrt(x - 1)", "range of x^2 + 1", "is x^3 even or odd", "period of sin(3x)", "asymptotes of 1/(x - 2)", "partial fractions of 1/(x^2 - 1)", "log base 2 of 64", "sqrt 50 simplified", "sin 30 degrees",
    "derivative of x^2 at 3", "derivative of sin(x) e^x", "integrate x^2", "integrate x^2 from 0 to 1", "limit of sin x / x as x goes to 0", "taylor series of e^x", "tangent line to x^2 at x = 1", "maximum of 4x - x^2", "minimize x^2 + y^2 subject to x + y = 1", "critical points of x^3 - 3x", "inflection points of x^3 - 3x",
    "area between y = x and y = x^2", "arc length of the curve x^2 from 0 to 1", "average value of x^2 on [0, 3]", "volume of revolution of x^2 rotated about the x-axis from 0 to 1", "implicit derivative of x^2 + y^2 = 25", "gradient of x^2 y", "where is x^3 - 3x increasing", "double integral of x y over x from 0 to 1 and y from 0 to 2", "radius of convergence of x^n/n", "sum of 1/n^2 from n = 1 to infinity", "does the series 1/n converge", "laplace transform of t^2", "solve y'' + y = 0", "a(n) = 2 a(n-1), a(0) = 3", "zeta(3)",
    "determinant of [[1,2],[3,4]]", "inverse of [[1,2],[3,4]]", "eigenvalues of [[2,1],[1,2]]", "[[1,2],[3,4]] * [[5,6],[7,8]]", "trace of [[1,2],[3,4]]", "transpose of [[1,2],[3,4]]", "rank of [[1,2],[2,4]]", "solve x + y = 3, x - y = 1 by elimination",
    "slope of the line through (1,2) and (3,8)", "equation of the line through (1,2) and (3,8)", "distance between (1,2) and (4,6)", "midpoint of (1,2) and (4,6)", "circle with center (1,2) and radius 3", "foci of the ellipse x^2/25 + y^2/9 = 1", "intersection of y = 2x + 1 and y = 4 - x",
    "subsets of {1,2,3}",
    "plot sin(x)", "plot x^2 and x + 2", "plot x^2 + y^2 = 4", "polar plot r = 1 + cos(t)", "parametric plot (cos t, sin 2t)", "plot z = x^2 - y^2", "vector field (-y, x)", "plot x^2 + y^2 < 4", "bar chart of 3, 5, 2",
    "mean of 2, 4, 9", "median of 3, 1, 4, 1, 5", "standard deviation of 2, 4, 4, 6", "probability of rolling a sum of 7 with 2 dice", "probability of 3 heads in 5 flips", "distribution of the sum of 2 dice",
    "5 feet 7 inches in cm", "100 km in miles", "72 fahrenheit in celsius", "20% tip on 45.50", "compound interest on 1000 at 5% for 10 years", "how many days from 2024-01-01 to 2024-12-25", "what day of the week is 2000-01-01",
    "population of France", "capital of Japan", "distance from Paris to Tokyo", "atomic number of gold", "molar mass of H2O", "balance H2 + O2 -> H2O", "speed of light", "mass of the electron", "radius of Mars", "kinetic energy of 2 kg at 3 m/s", "force with mass 5 kg and acceleration 3 m/s^2",
];
/// Words that carry a sentence but no subject
const SMALL: &str = "a about above after all also am an and any are as at be been before by can could did do does down each every find for from get give go goes going got had has have he her here him his how i if in into is it its just let like
make many may me more most much must my need new no not now of off on one only or other our out over per please put same say see shall she should show some such take tell than that the their them then there these they thing this those through to too two three four five six seven eight nine ten
under until up us use used using very want was way we were what when where which while who why will with work would write yes you your first last next long far big old high tall hot cold";
fn small(w: &str) -> bool {
    SMALL.split_whitespace().any(|s| s.eq_ignore_ascii_case(w))
}
/// Words about things that are outside what Quod knows, with an honest sentence
const OUTSIDE: &[(&str, &str)] = &[
    ("weather forecast temperature-in rain", "Quod has no live data, so it cannot tell the weather"),
    ("stock stocks shares bitcoin price prices", "Quod has no live prices"),
    ("dollars dollar euros euro usd eur gbp yen", "Quod does not convert currencies, because it has no live exchange rates"),
    ("movie movies film films song songs album", "Quod knows famous films, books, songs and paintings: who made them and when. It has no opinions about them, no plots and nothing of last week"),
    ("election elections", "Quod has no table of elections, and nobody can know how a coming one ends"),
    ("president minister king queen actor singer", "Quod knows well-known people of the past, holders of public office and winners of great prizes, but not everything about them, and little about living stars"),
    ("recipe translate meaning poem story joke love", "Quod answers questions that can be computed or looked up in its tables"),
];
fn word_list(t: &str) -> Vec<String> {
    t.split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty()).map(|w| w.to_lowercase()).collect()
}
/// The first word that means nothing here
fn stranger(t: &str) -> Option<String> {
    let small: std::collections::HashSet<&str> = SMALL.split_whitespace().collect();
    t.split(|c: char| !c.is_alphabetic()).find(|w| {
        let lo = w.to_lowercase();
        w.chars().count() > 2 && !small.contains(lo.as_str()) && !known(&lo) && !known(lo.trim_end_matches('s')) && meant(w).is_none() && !EXAMPLES.iter().any(|e| word_list(e).contains(&lo)) && !quod_engine::names::known(w) && !matches!(lo.as_str(), "sin" | "cos" | "tan" | "log" | "exp" | "sqrt" | "abs" | "max" | "min" | "gcd" | "lcm" | "det" | "mod")
    }).map(str::to_string)
}
/// Letters and units that stand in a question without saying what it is about.
fn subject(w: &str) -> Option<String> {
    let w = w.to_lowercase();
    (w.chars().count() > 2 && !small(&w) && !matches!(w.as_str(), "sin" | "cos" | "tan" | "calculate" | "calculator" | "calculation" | "number" | "numbers" | "value" | "formula" | "convert" | "question")).then(|| w.strip_suffix('s').filter(|w| w.len() > 3).unwrap_or(&w).to_string())
}
/// Words that say in which language somebody asks
const TONGUES: &[(&str, &str)] = &[
    ("German", "der die das und ist wie viel viele eine einen ein von aus mit für hat kostet was wieviel sind nach wenn auf im ich"),
    ("French", "le les une des est quel quelle combien font et avec pour dans sur je il elle sont du aux"),
    ("Spanish", "el los las una es cuánto cuanto cuántos cuantos que qué con para por y tiene son del cuál cual"),
    ("Italian", "il gli una quanto quanti è che con per sono della del di ha quale"),
];
/// When nothing is close: what else works, chosen by the form of the question. Whoever writes German hears that English is read.
pub fn otherwise(text: &str) -> String {
    // The y of y[n] = x[n] + y[n-1] is no Spanish
    let words: Vec<String> = word_list(text);
    let formula = text.contains('=');
    let count = |list: &str| words.iter().filter(|w| list.split(' ').any(|l| l == *w)).count();
    if let Some((_, l)) = TONGUES.iter().map(|(l, w)| (count(w), l)).max_by_key(|x| x.0).filter(|x| !formula && x.0 > 1 && x.0 > count("the is of and how what a in to are many much")) {
        return format!(" Questions are read in English, and this looks {l}. Only short notes with one school word work in other languages, such as \"ggT von 24 und 36\", \"PGCD de 24 et 36\" or \"raíz cuadrada de 144\".");
    }
    let has = |l: &str| count(l) > 0;
    let commas = text.matches(',').count() > 1 && text.contains(|c: char| c.is_ascii_digit());
    let v: [&str; 3] = if has("probability chance chances odds likely random dice coin") { ["probability of 3 heads in 5 flips", "probability of rolling a sum of 7 with 2 dice", "distribution of the sum of 2 dice"] }
        else if text.contains('%') || has("percent percentage") { ["what is 15% of 80", "20% tip on 45.50", "3/8 as a percentage"] }
        else if text.contains('=') || has("equation equations solve") { ["solve 2x + 3 = 7", "solve x + y = 5, x - y = 1", "solve x^2 > 4"] }
        else if commas { ["mean of 2, 4, 9", "bar chart of 3, 5, 2", "2, 5, 8, 11 next term"] }
        else if has("triangle circle square rectangle cone sphere cylinder cube angle side area volume perimeter") { ["area of a circle with radius 3", "volume of a cone with radius 3 and height 5", "distance between (1,2) and (4,6)"] }
        else if has("proof prove theorem true") { ["prove that the sum of two even numbers is even", "is 97 prime", "does q follow from p or q, not p"] }
        else if has("who where when which country city born") { ["population of France", "capital of Japan", "radius of Mars"] }
        else if has("day days date week month year time clock") { ["how many days from 2024-01-01 to 2024-12-25", "what day of the week is 2000-01-01", "7.75 h in hours and minutes"] }
        else { ["15% of 80", "solve 2x + 3 = 7", "population of France"] };
    format!(" What works is, for example, \"{}\", \"{}\" or \"{}\".", v[0], v[1], v[2])
}
/// The questions of a list that speak of the same thing as the text, the closest first. A word counts more, the fewer of
/// them have it; one that none of them has counts against all. Where less than half of what the text is about is there, a
/// question would only be beside the point, and nothing is offered.
pub fn close<'a>(text: &str, list: impl Iterator<Item = &'a str>) -> Vec<&'a str> {
    // "population of Atlantis" is about populations more than about Atlantis
    let head = text.to_lowercase().match_indices(" of ").map(|m| m.0).next().unwrap_or(text.len());
    let mut mine: Vec<(String, f64)> = vec![];
    for (t, share) in [(text.get(..head).unwrap_or(text), 1.0), (text.get(head..).unwrap_or(""), 0.6)] {
        word_list(t).iter().filter_map(|w| subject(w)).for_each(|w| if !mine.iter().any(|m| m.0 == w) { mine.push((w, share)) });
    }
    if mine.is_empty() || mine.len() > 60 {
        return vec![];
    }
    let numbers = |t: &str| t.contains(|c: char| c.is_ascii_digit());
    let mut often = vec![0usize; mine.len()];
    let (mut all, mut found) = (0, vec![]);
    for q in list {
        all += 1;
        let theirs = word_list(q);
        let hit: Vec<usize> = (0..mine.len()).filter(|k| theirs.iter().any(|t| t.starts_with(&mine[*k].0) && t.len() <= mine[*k].0.len() + 2)).collect();
        hit.iter().for_each(|k| often[*k] += 1);
        if !hit.is_empty() {
            found.push((hit, theirs.len(), q));
        }
    }
    let weight = |k: &usize| ((all + 1) as f64 / (often[*k] as f64 + 0.5)).ln().clamp(0.1, 4.0) * mine[*k].1;
    let whole: f64 = (0..mine.len()).map(|k| weight(&k)).sum();
    let mut v: Vec<(f64, &str)> = found.into_iter().map(|(hit, n, q)| (hit.iter().map(weight).sum::<f64>() / whole, n, q)).filter(|x| x.0 > 0.501).map(|(w, n, q)| (w - 0.01 * n as f64 + if numbers(q) && numbers(text) { 0.1 } else { 0.0 }, q)).collect();
    v.sort_by(|a, b| b.0.total_cmp(&a.0));
    v.into_iter().fold(vec![], |mut v, x| { if !v.contains(&x.1) { v.push(x.1) } v })
}
pub fn problem(text: &str, why: String, cx: &Context, brain: &mut dyn Brain) -> Problem {
    let (t, _) = tidy(text);
    let outside = word_list(&t).iter().find_map(|w| OUTSIDE.iter().find(|o| o.0.split(' ').any(|x| x == w)).map(|o| (w.clone(), o.1)));
    // Refusals of the old reader about things that are answered elsewhere now would mislead
    let decided = crate::wording::decline(&t).is_some();
    // Two numbers make it a sum about prices or recipes, and no question for the news
    let sums = t.split(|c: char| !c.is_ascii_digit()).filter(|w| !w.is_empty()).count() > 1;
    // A sum in euros needs no exchange rate
    let exchange = ["to", "in", "into"].iter().any(|w| crate::words::has_word(&t, &[w])) || word_list(&t).iter().filter(|w| OUTSIDE[2].0.split(' ').any(|x| x == *w)).count() > 1;
    let outside = outside.filter(|o| !decided && crate::change::unread(&t).is_none() && if o.1.contains("exchange") { exchange } else { !sums });
    let stale = !decided && (why.is_empty() || why.starts_with("Quod ") || why.contains(". Try, for example, ") || why.starts_with("A percentage needs") || why.starts_with("It is not clear what this is a percentage of") && stranger(&t).is_some() || why.starts_with("I don't recognize the character") || why.contains("I don't know what") || why.contains("Write the equations"));
    let odd = stranger(&t);
    // A name that the facts do not have: "I don't know a country called 'Narnia'"
    let named = why.split_once(" called '").and_then(|(_, r)| r.split_once('\'')).map(|(n, _)| n.to_string());
    let word = named.or_else(|| outside.as_ref().map(|o| o.0.clone()).or_else(|| if stale { odd.clone() } else { None }));
    let message = match (&outside, &word) {
        (Some((_, m)), _) => format!("{m}."),
        (None, _) if !stale => {
            let m = why.trim_end_matches('.');
            if m.ends_with(['?', '!']) { m.to_string() } else { format!("{m}.") }
        }
        (None, Some(w)) => format!("The word \"{w}\" was not understood in this question."),
        (None, None) => "This was not understood as a question that can be worked out.".into(),
    };
    let mut near: Vec<Link> = vec![];
    // The same question without the strange word may be a fine one
    if let Some(w) = odd {
        let cut = t.split(' ').filter(|x| !x.trim_matches(|c: char| !c.is_alphanumeric()).eq_ignore_ascii_case(&w)).collect::<Vec<_>>().join(" ");
        let lost = |w: &str| w.len() == 1 && w.chars().all(char::is_alphabetic) || small(w);
        let mut v: Vec<&str> = cut.split(' ').collect();
        while v.first().is_some_and(|w| lost(w)) {
            v.remove(0);
        }
        while v.last().is_some_and(|w| lost(w)) {
            v.pop();
        }
        let cut = v.join(" ");
        // Without the word that says what is asked for, the rest is another question
        let asked = t.split(' ').map(|x| x.trim_matches(|c: char| !c.is_alphanumeric())).find(|x| x.chars().count() > 2 && !small(x)).is_some_and(|x| x.eq_ignore_ascii_case(&w));
        if !asked && v.len() > 1 && read::works(&cut, cx, brain) {
            near.push(Link::new(cut.clone(), cut));
        }
    }
    // Nothing in the tables of Quod helps with the news
    if outside.is_none() {
        for q in close(&t, EXAMPLES.iter().copied()).into_iter().take(6) {
            if near.len() == 3 {
                break;
            }
            if !near.iter().any(|l| l.query == q) && read::works(q, cx, brain) {
                near.push(Link::new(q, q));
            }
        }
    }
    Problem { message, word, nearest: near }
}
