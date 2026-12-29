//! From letters to words, numbers with their units, shares, factors and times of day.
use quod_num::Rat;
use std::collections::BTreeMap;

/// Powers of what is measured or counted: metres, kilograms, seconds, `$` for whatever currency the story has, `deg` for a
/// temperature, months, and every thing by its own name. `{$: 1, notebook: -1}` is a price for each notebook.
pub type Units = BTreeMap<String, i32>;
/// What is measured, and so neither counted nor called by a name
pub const BASES: &str = "$ s m l kg deg month time bit A K % clock";
pub fn one(n: &str) -> Units {
    Units::from([(n.to_string(), 1)])
}
/// a * b^e
pub fn join(a: &Units, b: &Units, e: i32) -> Units {
    let mut u = a.clone();
    for (n, k) in b { *u.entry(n.clone()).or_insert(0) += k * e }
    u.retain(|_, k| *k != 0);
    u
}
/// A unit as it was typed: what it measures, how much of the base unit it is, and its name
#[derive(Clone, Debug, PartialEq)]
pub struct Unit {
    pub u: Units,
    pub size: Rat,
    pub name: String,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Tok {
    Num(Rat, Option<Unit>),
    /// A quarter, 25 %
    Share(Rat),
    /// Twice, 3 times
    Times(Rat),
    /// Minutes after midnight
    Clock(Rat),
    Word(String),
    Comma,
    Stop,
}
#[derive(Clone, Debug)]
pub struct Token {
    pub t: Tok,
    pub raw: String,
}
pub fn is(w: &str, list: &str) -> bool {
    !w.is_empty() && list.split(' ').any(|x| x == w)
}
pub fn singular(w: &str) -> String {
    const ODD: &[(&str, &str)] = &[("children", "child"), ("kids", "child"), ("kid", "child"), ("people", "person"), ("persons", "person"), ("men", "man"), ("women", "woman"), ("feet", "foot"), ("geese", "goose"), ("mice", "mouse"), ("teeth", "tooth"), ("loaves", "loaf"),
        ("halves", "half"), ("knives", "knife"), ("shelves", "shelf"), ("leaves", "leaf"), ("wolves", "wolf"), ("boxes", "box"), ("buses", "bus"), ("glasses", "glass"), ("classes", "class"), ("dresses", "dress"), ("potatoes", "potato"), ("tomatoes", "tomato"), ("cookies", "cookie"), ("movies", "movie"), ("pies", "pie"), ("ties", "tie"), ("oxen", "ox")];
    if let Some(x) = ODD.iter().find(|x| x.0 == w) { return x.1.into() }
    if w.ends_with("buses") { return w[..w.len() - 2].into() }
    if let Some(r) = w.strip_suffix("ies").filter(|r| r.len() > 1) { return format!("{r}y") }
    if let Some(r) = ["ches", "shes", "xes", "sses"].iter().find_map(|e| w.strip_suffix("es").filter(|_| w.ends_with(e))) { return r.into() }
    w.strip_suffix('s').filter(|r| r.len() > 1 && !r.ends_with(['s', 'u', 'i'])).unwrap_or(w).into()
}
pub fn plural(w: &str) -> bool {
    is(w, "people children men women sheep fish cattle geese mice feet deer police") || w.len() > 2 && singular(w) != w
}
const MEASURES: &str = "mm cm dm m km millimetre millimeter centimetre centimeter metre meter kilometre kilometer inch inches foot feet yard mile mg g kg t gram gramme kilogram kilo tonne lb lbs pound oz ounce ml cl dl l millilitre milliliter centilitre litre liter decilitre gallon pint quart ha hectare acre
    s sec second min minute h hr hour day week fortnight mph km/h kmh kph m/s m2 cm2 mm2 km2 m² cm² km² mm² m^2 cm^2 km^2 m3 cm3 m³ cm³ m^3 cm^3 sqm kb mb gb tb kwh wh watt kw kilowatt cal kcal calorie kilocalorie";
/// The unit that begins with these words, and how many of them it takes.
pub fn measure(w: &[&str], pounds: bool) -> Option<(Unit, usize)> {
    let low = w.first()?.to_lowercase();
    let s = low.strip_suffix('s').filter(|s| s.len() > 2).unwrap_or(&low);
    let own = |n: &str, size: Rat, name: &str| Some((Unit { u: one(n), size, name: name.into() }, 1));
    match &*low {
        "€" | "euro" | "euros" | "eur" => return own("$", Rat::one(), "euros"),
        "$" | "dollar" | "dollars" | "bucks" | "usd" => return own("$", Rat::one(), "dollars"),
        "£" | "quid" | "gbp" => return own("$", Rat::one(), "pounds"),
        "pound" | "pounds" if pounds => return own("$", Rat::one(), "pounds"),
        "cent" | "cents" | "ct" | "pence" | "p" => return own("$", Rat::frac(1, 100), if s == "pence" || s == "p" { "pence" } else { "cents" }),
        "degree" | "degrees" | "°" | "°c" | "°f" => return Some((Unit { u: one("deg"), size: Rat::one(), name: "degrees".into() }, 1 + w.get(1).is_some_and(|w| is(&w.to_lowercase(), "celsius fahrenheit c")) as usize)),
        "month" | "months" => return own("month", Rat::one(), "months"),
        "year" | "years" => return own("month", Rat::from(12), "years"),
        _ => {}
    }
    let power = match &*low { "square" | "sq" => 2, "cubic" => 3, _ => 0 };
    if power > 0 {
        let (x, n) = measure(&w[1..], pounds)?;
        return (x.u == one("m")).then(|| (Unit { u: Units::from([("m".into(), power)]), size: x.size.pow(power as i64), name: format!("{low} {}", x.name) }, n + 1));
    }
    if !is(s, MEASURES) && !is(&low, MEASURES) { return None }
    // "9 h" and "9 H" are the same, "5 M" is no length
    let power = low.strip_suffix(['2', '²', '3', '³']).filter(|r| !r.contains('^')).map(|r| format!("{r}^{}", if low.ends_with(['2', '²']) { 2 } else { 3 }));
    let own = if s == "kilo" { "kg" } else { &low };
    let x = power.and_then(|p| quod_area::unit::unit(&p)).or_else(|| quod_area::unit::unit(if low.len() == 1 && low != "t" { w[0] } else { own })).or_else(|| quod_area::unit::unit(s))?;
    if x.pi != 0 || x.root != 1 { return None }
    const BASE: [&str; 10] = ["m", "kg", "s", "A", "K", "mol", "cd", "rad", "bit", "$"];
    let u: Units = BASE.iter().zip(x.dim).filter(|x| x.1 != 0).map(|(n, k)| (n.to_string(), k / quod_area::unit::WHOLE)).collect();
    // Litres are kept apart from cubic metres, or litres for each metre would be square metres
    let cube = low.contains(['3', '³']);
    let (u, size) = if u == Units::from([("m".into(), 3)]) && !cube { (one("l"), &x.factor * &Rat::from(1000)) } else { (u, x.factor) };
    let name = if w[0].len() < 3 || w[0].contains(['/', '^', '²', '³']) || is(&low, "km kmh kph mph sqm kwh lbs min sec cm2 km2 mm2 cm3 hr gb mb tb kb wh kcal") { w[0].into() } else if low.ends_with('s') || low == "feet" { low.clone() } else if low == "foot" { "feet".into() } else if low == "inch" { "inches".into() } else { format!("{low}s") };
    Some((Unit { u, size, name }, 1))
}
fn digits(t: &str) -> Option<Rat> {
    let (neg, t) = t.strip_prefix(['-', '−']).map_or((false, t), |r| (true, r));
    if !t.starts_with(|c: char| c.is_ascii_digit() || c == '.') { return None }
    let r = match t.split_once('/') {
        Some((a, b)) => { let b = digits(b)?; if b.is_zero() { return None } &digits(a)? / &b }
        None if t.contains(',') => {
            let v: Vec<&str> = t.split(',').collect();
            let thousands = v[1..].iter().all(|p| p.split('.').next().is_some_and(|p| p.len() == 3)) && v[0].len() < 4 && v[0] != "0";
            // 2,50 is what many countries write for 2.50
            if thousands { Rat::parse(&t.replace(',', ""))? } else if v.len() == 2 && !t.contains('.') && v[1].len() < 3 { Rat::parse(&t.replace(',', "."))? } else { return None }
        }
        None if t.chars().all(|c| c.is_ascii_digit() || c == '.') => Rat::parse(t)?,
        None => return None,
    };
    Some(if neg { -&r } else { r })
}
const SMALL: [&str; 21] = ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen", "twenty"];
const TENS: [&str; 8] = ["twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];
/// A number in digits or words: how much, and how many words
fn number(w: &[String]) -> Option<(Rat, usize)> {
    let small = |t: &str| SMALL.iter().position(|n| *n == t).map(|k| Rat::from(k as i64)).or_else(|| TENS.iter().position(|n| *n == t).map(|k| Rat::from(10 * k as i64 + 20)))
        .or_else(|| { let (a, b) = t.split_once('-')?; Some(Rat::from(10 * TENS.iter().position(|n| *n == a)? as i64 + 20 + SMALL[1..10].iter().position(|n| *n == b)? as i64 + 1)) });
    let first = w.first()?;
    let next = |k: usize| w.get(k).map_or("", |x| x.as_str());
    let large = |t: &str| match t { "hundred" => Some(100), "thousand" => Some(1000), "million" => Some(1_000_000), "dozen" => Some(12), _ => None };
    let (mut v, mut n) = match digits(first).or_else(|| small(first)) {
        Some(v) => (v, 1),
        None if is(first, "a an") && large(next(1)).is_some() => (Rat::one(), 1),
        None if first == "half" && next(1) == "a" && next(2) == "dozen" => return Some((Rat::from(6), 3)),
        None => return None,
    };
    let tens = v.is_int() && TENS.contains(&&**first);
    if let Some(k) = SMALL[1..10].iter().position(|x| tens && *x == next(n)) { v = &v + &Rat::from(k as i64 + 1); n += 1 }
    while let Some(k) = large(next(n)) {
        v = &v * &Rat::from(k);
        n += 1;
        let more = if next(n) == "and" { n + 1 } else { n };
        if let Some(x) = small(next(more)).filter(|x| k > 12 && *x < Rat::from(k)) { v = &v + &x; n = more + 1 }
    }
    // 2 1/2, two and a half
    let part = match (next(n), next(n + 1), next(n + 2)) {
        (f, ..) if f.contains('/') && v.is_int() => digits(f).map(|f| (f, 1)),
        ("and", "a", "half") => Some((Rat::frac(1, 2), 3)),
        ("and", "a", "quarter") => Some((Rat::frac(1, 4), 3)),
        ("and", "three", "quarters") => Some((Rat::frac(3, 4), 3)),
        ("and", f, _) if f.contains('/') && v.is_int() => digits(f).map(|f| (f, 2)),
        _ => None,
    };
    if let Some((f, k)) = part.filter(|p| p.0 < Rat::one()) { v = &v + &f; n += k }
    Some((v, n))
}
fn part(w: &str) -> Option<i64> {
    ["half", "third", "quarter", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth"].iter().position(|x| *x == singular(w)).map(|k| k as i64 + 2)
}
/// The words of a text, with a sign for every stop, and what is glued to a number taken apart.
fn words(t: &str) -> Vec<(String, String)> {
    let mut v: Vec<(String, String)> = vec![];
    let t = t.replace(['\u{2019}', '\u{2018}'], "'").replace(['(', ')', '"', '“', '”'], " ").replace('\n', " . ").replace(" – ", ", ").replace(" - ", ", ");
    for raw in t.split_whitespace() {
        let mut core = raw;
        let mut ends = vec![];
        while let Some(c) = core.chars().last().filter(|c| matches!(c, '.' | ',' | '?' | '!' | ';' | ':')) {
            core = &core[..core.len() - 1];
            ends.insert(0, if matches!(c, ',' | ':') { "," } else { "." });
        }
        let mut push = |x: &str| if !x.is_empty() { v.push((x.to_lowercase(), x.to_string())) };
        let num = |c: char| c.is_ascii_digit() || matches!(c, '.' | ',' | '/');
        if let Some(c) = core.chars().next().filter(|c| matches!(c, '$' | '€' | '£')) {
            let r = &core[c.len_utf8()..];
            let k = r.find(|c| !num(c)).unwrap_or(r.len());
            push(r[..k].trim_end_matches('/'));
            push(&c.to_string());
            push(if r[..k].ends_with('/') { "per" } else { "" });
            push(r[k..].trim_start_matches(['-']));
        } else if core.starts_with(|c: char| c.is_ascii_digit()) && !core.contains(':') {
            let k = core.find(|c| !num(c)).unwrap_or(core.len());
            push(&core[..k]);
            push(core[k..].trim_start_matches('-'));
        } else if let Some((a, b)) = core.split_once('/').filter(|(a, _)| matches!(*a, "€" | "$" | "£") || !a.is_empty() && !a.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '-' | '.'))).filter(|_| !is(&core.to_lowercase(), MEASURES)) {
            push(a);
            push("per");
            push(b);
        } else {
            push(core);
        }
        ends.into_iter().for_each(|e| v.push((e.into(), e.into())));
    }
    v
}
/// Nothing if a number stands in a form that is not known
pub fn lex(t: &str) -> Option<Vec<Token>> {
    let w = words(t);
    let low: Vec<String> = w.iter().map(|x| x.0.clone()).collect();
    let text = t.to_lowercase();
    let pounds = text.contains('£') || !["$", "€", "euro", "dollar", "lbs", "weigh", "heavy", "pounds of", "pound of", "ounce"].iter().any(|x| text.contains(x));
    let at = |k: usize| low.get(k).map_or("", |x| x.as_str());
    let (mut v, mut k) = (vec![], 0);
    while k < w.len() {
        let from = k;
        let unit = |k: usize| measure(&w[k.min(w.len())..].iter().take(3).map(|x| x.1.as_str()).collect::<Vec<_>>(), pounds);
        let clock = |t: &str| { let (h, m) = t.split_once(':')?; let (h, m) = (h.parse::<i64>().ok().filter(|h| *h < 25)?, m.parse::<i64>().ok().filter(|x| m.len() == 2 && *x < 60)?); Some(60 * h + m) };
        let half = |k: usize| match at(k) { "am" | "a.m" => Some(0), "pm" | "p.m" => Some(720), _ => None };
        let t = if let Some(m) = clock(at(k)) {
            k += 1;
            let m = match half(k) { Some(p) => { k += 1; m % 720 + p } None => m };
            Tok::Clock(Rat::from(m))
        } else if let (Some(h), Some(p)) = (at(k).parse::<i64>().ok().filter(|h| (1..13).contains(h)), half(k + 1)) {
            k += 2;
            Tok::Clock(Rat::from(h % 12 * 60 + p))
        } else if let Some(h) = at(k).parse::<i64>().ok().filter(|h| (0..25).contains(h) && is(at(k + 1), "o'clock oclock")) {
            k += 2;
            Tok::Clock(Rat::from(60 * h))
        } else if is(at(k), "twice double doubles doubled triple triples tripled thrice") {
            k += 1;
            if is(at(k), "a per each every") && at(k - 1) == "twice" { Tok::Num(Rat::from(2), Some(Unit { u: one("time"), size: Rat::one(), name: "times".into() })) } else { Tok::Times(Rat::from(if at(k - 1).starts_with('t') && at(k - 1) != "twice" { 3 } else { 2 })) }
        } else if is(at(k), "halve halved") || at(k) == "halves" && is(at(k + 1), "it the this that them") {
            k += 1;
            Tok::Times(Rat::frac(1, 2))
        } else if at(k) == "one" && (k > 0 || text.contains("the other")) && (k > 0 && is(at(k - 1), "the a this that second first third other another next last each every which big small large new old only") || is(at(k + 1), "of has is was") || text.contains("the other") && (at(k + 1) == "at" || at(k + 1).ends_with('s'))) {
            // "The other one" is no number
            k += 1;
            Tok::Word("one".into())
        } else if at(k) == "as" && is(at(k + 1), "many much old tall long heavy") && (is(at(k + 2), "as") || is(at(k + 3), "as")) && k > 0 && !matches!(v.last(), Some(Token { t: Tok::Times(_) | Tok::Num(..) | Tok::Share(_), .. })) {
            // As many as the others: once as many
            Tok::Times(Rat::one())
        } else if let Some((r, n)) = number(&low[k..]) {
            k += n;
            // Three quarters; one third
            if let Some(d) = part(at(k)).filter(|_| r.is_int() && r < Rat::from(20) && (at(k - 1) != "1" || at(k) != "second")) {
                k += 1;
                share(&r / &Rat::from(d), &mut k, &at, &unit)
            } else if is(at(k), "% percent") { k += 1; Tok::Share(&r / &Rat::from(100))
            } else if at(k) == "per" && at(k + 1) == "cent" { k += 2; Tok::Share(&r / &Rat::from(100))
            } else if is(at(k), "times time") && !(is(at(k + 1), "a an per each every daily in") || v.is_empty() && r.is_one()) { k += 1; Tok::Times(r)
            } else if let Some((u, n)) = unit(k).filter(|_| !(at(k) == "second" && r.is_one())) {
                k += n;
                let mut r = &r * &u.size;
                // 2 hours and 30 minutes, 5 feet 8 inches
                while let Some((x, m)) = { let j = if at(k) == "and" { k + 1 } else { k }; number(&low[j.min(low.len())..]).and_then(|(x, a)| unit(j + a).map(|(y, b)| (x, y, j + a + b))).filter(|(_, y, _)| y.u == u.u && y.size < u.size && (u.u == one("s") || at(k) != "and" && u.u.len() == 1 && u.u != one("$"))).map(|(x, y, m)| (&x * &y.size, m)) } {
                    r = &r + &x;
                    k = m;
                }
                if at(k) == "and" && at(k + 1) == "a" && at(k + 2) == "half" { r = &r + &(&u.size / &Rat::from(2)); k += 3 }
                Tok::Num(r, Some(u))
            } else if low[from].contains('/') && r < Rat::one() && n == 1 { Tok::Share(r)
            } else { Tok::Num(r, None) }
        } else if let Some(d) = part(at(k)).filter(|d| *d == 2) { k += 1; share(Rat::frac(1, d), &mut k, &at, &unit)
        } else if let Some(d) = part(at(k + 1)).filter(|_| is(at(k), "a one")) { k += 2; share(Rat::frac(1, d), &mut k, &at, &unit)
        } else if let Some((u, n)) = unit(k + 1).filter(|(u, _)| at(k) == "an" && at(k + 1) == "hour" && u.u == one("s") && v.last().is_none_or(|t: &Token| matches!(&t.t, Tok::Word(w) if is(w, "for after in about takes lasts within")))) {
            k += 1 + n;
            let more = if at(k) == "and" && at(k + 1) == "a" && at(k + 2) == "half" { k += 3; Rat::frac(3, 2) } else { Rat::one() };
            Tok::Num(&more * &u.size, Some(u))
        } else {
            k += 1;
            match at(k - 1) { "." => Tok::Stop, "," => Tok::Comma, x if x.contains(|c: char| c.is_ascii_digit()) || x.contains(['=', '%', '+', '[', '{', '*', '^', '$', '€', '£', '<', '>']) => return None, x => Tok::Word(x.into()) }
        };
        // Year 7, room 12: a name and no amount
        let t = match (&t, v.last().map(|t: &Token| &t.t)) { (Tok::Num(r, None), Some(Tok::Word(w))) if r.is_int() && is(w, "year grade room platform route chapter highway") && (at(k).len() < 2 || is(at(k), "and is are has have to at in on")) => Tok::Word(format!("no{r}")), _ => t };
        v.push(Token { t, raw: w[from..k].iter().fold(String::new(), |s, x| if s.is_empty() || matches!(&*x.1, "." | ",") { s + &x.1 } else { s + " " + &x.1 }) });
    }
    // Two currencies need a rate between them, which is no price
    let coins = |n: &str| v.iter().any(|t| matches!(&t.t, Tok::Num(_, Some(u)) if u.name == n));
    if ["euros", "dollars", "pounds"].iter().filter(|n| coins(n) && !(**n == "pounds" && !pounds)).count() > 1 { return None }
    Some(v)
}
/// Half an hour is an amount, half as many a factor, and half of them a share.
fn share<'a>(r: Rat, k: &mut usize, at: &dyn Fn(usize) -> &'a str, unit: &dyn Fn(usize) -> Option<(Unit, usize)>) -> Tok {
    if at(*k) == "as" { return Tok::Times(r) }
    // Per half hour
    if is(at(*k), "hour year mile kilometre kilo litre") { if let Some((u, n)) = unit(*k) { *k += n; return Tok::Num(&r * &u.size, Some(u)) } }
    let j = *k + (at(*k) == "of") as usize;
    let j = j + is(at(j), "a an") as usize;
    match unit(j).filter(|_| j > *k) {
        Some((u, n)) => { *k = j + n; Tok::Num(&r * &u.size, Some(u)) }
        None => Tok::Share(r),
    }
}
