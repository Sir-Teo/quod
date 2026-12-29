//! Questions about two things that no reader has beside each other: "is texas bigger than france", "which is longer 5 miles
//! or 7 km", "does ice float", "how heavy is 1 m3 of gold". Each side is a measure, or a question of its own to the readers
//! that know it; here the two answers are only compared or multiplied. Nothing is said unless both sides have one.
use quod_area::unit;
use quod_ask::{fits, Answer, Body, Card, Grade, Page, Piece, Reading, Row};
use quod_expr::Expr;
use quod_num::Rat;

/// A word that compares: which way, what is asked about things, with the name of that measure, and what a measure has to be.
struct Word {
    more: &'static str,
    less: &'static str,
    ask: &'static [(&'static str, &'static str)],
    of: &'static [&'static str],
}
const WORDS: &[Word] = &[
    Word { more: "bigger|larger|greater|more", less: "smaller|less", ask: &[("area", "area of {}"), ("diameter", "diameter of {}"), ("population", "population of {}"), ("weight", "how much does {} weigh")], of: &[] },
    Word { more: "populous", less: "", ask: &[("population", "population of {}")], of: &["%"] },
    Word { more: "taller|higher", less: "lower", ask: &[("height", "height of {}")], of: &["m"] },
    Word { more: "", less: "shorter", ask: &[("height", "height of {}"), ("length", "length of {}")], of: &["m", "s"] },
    Word { more: "longer", less: "", ask: &[("length", "length of {}")], of: &["m", "s"] },
    Word { more: "farther|further", less: "closer|nearer", ask: &[], of: &["m"] },
    Word { more: "deeper", less: "shallower", ask: &[("depth", "depth of {}")], of: &["m"] },
    // Lead is heavier than gold by the weight of its atoms, and nobody asks for that: with a stuff its density is meant
    Word { more: "heavier", less: "lighter", ask: &[("density", "density of {}"), ("mass", "mass of {}"), ("weight", "how much does {} weigh")], of: &["kg"] },
    Word { more: "denser", less: "", ask: &[("density", "density of {}")], of: &["kg/m^3"] },
    Word { more: "hotter|warmer", less: "colder|cooler", ask: &[("temperature", "mean temperature of {}"), ("temperature", "how hot is {}"), ("temperature", "temperature of {}")], of: &["K"] },
    Word { more: "faster|quicker", less: "slower", ask: &[("top speed", "top speed of {}"), ("speed", "speed of {}")], of: &["m/s"] },
];
/// A litre of water weighs a kilogram; a little less when it is warm.
const WATER: f64 = 1000.0;

pub(crate) struct Side {
    /// As it was typed
    pub(crate) name: String,
    /// What was read, and what stands there
    pub(crate) read: String,
    pub(crate) shown: String,
    /// In base units, the least and the most that the sources say
    pub(crate) at: [f64; 2],
    /// The same without rounding, for a measure that was typed
    pub(crate) exact: Option<Rat>,
    pub(crate) unit: String,
    pub(crate) dim: unit::Dim,
    pub(crate) query: Option<String>,
    pub(crate) cards: Vec<Card>,
    pub(crate) said: Vec<String>,
    /// How it was read, for what was guessed there
    pub(crate) reading: Reading,
    pub(crate) measure: &'static str,
}
pub(crate) type Ask<'a> = dyn FnMut(&str) -> Page + 'a;

/// "5'9", "5 ft 9 in", "a mile", "1 h 45 min", "100 f" where a temperature is meant.
fn amount(t: &str, wants: &[&str]) -> Option<Expr> {
    let t = &t.split(' ').map(|w| if matches!(w, "kilo" | "kilos") { "kg" } else { w }).collect::<Vec<_>>().join(" ");
    let low = t.trim().trim_end_matches('.').to_lowercase();
    let low = ["half a ", "half an "].iter().find_map(|h| low.strip_prefix(h)).map_or(low.clone(), |r| format!("1/2 {r}"));
    let t = ["a ", "an ", "one "].iter().find_map(|a| low.strip_prefix(a)).filter(|u| unit::unit(u).is_some()).map_or(if low.starts_with("1/2 ") { low.clone() } else { t.trim().to_string() }, |u| format!("1 {u}"));
    if let Some((f, i)) = t.split_once('\'') {
        let i = i.trim_end_matches(['"', '\'']).trim();
        let (f, i) = (f.parse::<u32>().ok()?, if i.is_empty() { 0.0 } else { i.parse::<f64>().ok().filter(|i| *i < 12.0)? });
        return unit::read(&format!("{} in", 12.0 * f as f64 + i));
    }
    if wants.contains(&"K") {
        return unit::read_as(&t, "K");
    }
    if let Some(q) = unit::read(&t) {
        return Some(q);
    }
    // Two measures of one kind behind each other, the larger first
    let w: Vec<&str> = t.split(' ').collect();
    let [n, u, m, v @ ..] = &w[..] else { return None };
    let (a, b) = (unit::read(&format!("{n} {u}"))?, unit::read(&format!("{m} {}", match v { [] => "in", [v] => v, _ => return None }))?);
    let ((x, d), (y, e)) = (size(&a)?, size(&b)?);
    (d == e && y < x && (!v.is_empty() || matches!(*u, "ft" | "feet" | "foot"))).then(|| Expr::call("Plus", vec![a, b]))
}
/// A quantity in base units.
pub(crate) fn size(q: &Expr) -> Option<(f64, unit::Dim)> {
    if let Some(v) = q.args_of("Plus") {
        let p: Vec<_> = v.iter().map(size).collect::<Option<_>>()?;
        return Some((p.iter().map(|x| x.0).sum(), p[0].1));
    }
    let [v, u] = q.args_of("Quantity")? else { return None };
    let u = unit::unit(u.as_str()?).filter(|u| u.coin.is_none())?;
    let v = v.as_rat().map(|r| r.to_f64()).or_else(|| v.as_real())?;
    Some(((v * u.factor.to_f64() * std::f64::consts::PI.powi(u.pi)).powf(1.0 / u.root as f64) + u.zero.to_f64(), u.dim))
}
/// "695,668 km^2", "2.7 g/cm^3 to 2.9 g/cm^3", "1337.33 K (1064.18 °C)" as older readers write them.
fn written(t: &str) -> Option<Expr> {
    let t = t.trim_start_matches(['≈', ' ']).trim_start_matches("about ");
    let end = [" (", ", but", " to ", ";"].iter().filter_map(|e| t.find(e)).min().unwrap_or(t.len());
    let t = &t[..end];
    unit::read(t).or_else(|| Some(unit::quantity(unit::typed(t.strip_suffix(" people")?)?, "%")))
}
/// `v` in four digits, or as many as it takes to write it out.
pub(crate) fn short(v: f64) -> String {
    let places = (3 - v.abs().max(1e-300).log10().floor() as i32).clamp(0, 12);
    let ten = 10f64.powi(3 - v.abs().max(1e-300).log10().floor() as i32);
    let r = if places == 0 { (v * ten).round() / ten } else { v };
    let t = format!("{r:.*}", places as usize);
    let t = if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.').to_string() } else { t };
    let (sign, whole, rest) = match t.strip_prefix('-') { Some(t) => ("-", t.to_string(), String::new()), None => ("", t.clone(), String::new()) };
    let (whole, rest) = whole.split_once('.').map_or((whole.clone(), rest), |(a, b)| (a.into(), format!(".{b}")));
    let n = whole.len();
    let grouped: String = whole.chars().enumerate().flat_map(|(k, c)| [(k > 0 && n > 4 && (n - k) % 3 == 0).then_some(','), Some(c)]).flatten().collect();
    format!("{sign}{grouped}{rest}")
}
/// The size in base units as a number of `u`.
pub(crate) fn within(v: f64, u: &str) -> Option<f64> {
    let u = unit::unit(u)?;
    Some((v - u.zero.to_f64()) / u.factor.to_f64() / std::f64::consts::PI.powi(u.pi))
}
/// The same as a fraction, unless pi or a root is in the unit.
fn exact(q: &Expr) -> Option<Rat> {
    if let Some(v) = q.args_of("Plus") {
        return v.iter().map(exact).try_fold(Rat::zero(), |s, x| Some(&s + &x?));
    }
    let [v, u] = q.args_of("Quantity")? else { return None };
    let u = unit::unit(u.as_str()?).filter(|u| u.pi == 0 && u.root == 1)?;
    Some(&(&v.as_rat()? * &u.factor) + &u.zero)
}
impl Side {
    pub(crate) fn measure(name: &str, wants: &[&str]) -> Option<Side> {
        let q = amount(name, wants)?;
        let (v, dim) = size(&q)?;
        let unit = q.args_of("Quantity").or_else(|| q.args_of("Plus")?[0].args_of("Quantity"))?[1].as_str()?.to_string();
        Some(Side { name: name.into(), read: name.into(), shown: name.into(), at: [v, v], exact: exact(&q), unit, dim, query: None, cards: vec![], said: vec![], reading: Reading::default(), measure: "" })
    }
    /// What the readers know of a thing, if that is one measure.
    pub(crate) fn thing(name: &str, measure: &'static str, question: &str, ask: &mut Ask) -> Option<Side> {
        let q = question.replace("{}", name);
        let mut p = ask(&q);
        let a = p.answer.take().filter(|a| a.lines.len() == 1 && (a.grade.is_badge() || a.grade == Grade::ESTIMATE) && p.reading.corrected.is_empty())?;
        let line = a.lines[0].text.clone();
        let v = a.value.clone().filter(|v| v.args_of("Quantity").is_some()).or_else(|| written(&line)).or_else(|| (measure == "population").then(|| unit::quantity(a.value.clone().unwrap_or(Expr::from(0)), "%")))?;
        let (at, dim) = size(&v)?;
        // The weight of an atom is not what a stuff weighs
        let unit = v.args_of("Quantity")?[1].as_str()?.to_string();
        if matches!(&unit[..], "u" | "Da" | "g/mol") || at <= 0.0 {
            return None;
        }
        let range = line.split_once("range from ").and_then(|(_, r)| r.split_once(" to ")).and_then(|(a, b)| Some([size(&written(a)?)?.0, size(&written(b)?)?.0]));
        let shown = if range.is_some() { line.split(", but").next().unwrap_or(&line).to_string() } else { line };
        let said = p.cards.iter().filter_map(|c| if let Body::Notes(v) = &c.body { Some(v.clone()) } else { None }).flatten().chain(p.reading.conventions.iter().cloned()).collect();
        p.cards.retain(|c| matches!(c.body, Body::Sources(_)));
        // Texas and not texas, where the reader wrote it so
        let name = p.reading.text.to_lowercase().find(&name.to_lowercase()).and_then(|k| p.reading.text.get(k..k + name.len())).unwrap_or(name);
        Some(Side { name: name.into(), read: p.reading.text.clone(), shown, at: range.unwrap_or([at, at]), exact: None, unit, dim, query: Some(q), cards: p.cards, said, reading: p.reading, measure })
    }
}
/// The page of an answer from two others.
pub(crate) fn page(text: &str, title: &str, read: String, line: String, sides: Vec<Side>, why: &str, mut notes: Vec<String>) -> Page {
    let sourced = sides.iter().any(|s| s.query.is_some());
    let mut p = Page { reading: Reading { area: "comparing", text: read, ..Reading::default() }, ..Page::of(text) };
    p.answer = Some(Answer { title: title.into(), lines: vec![line.into()], value: None, decimal: None, unit: None, grade: if sourced { Grade::DERIVED } else { Grade::EXACT }, reason: why.into(), conditions: vec![] });
    let row = |s: &Side| Row { label: s.read.clone(), value: Piece::from(s.shown.clone()), grade: if s.query.is_some() { Grade::SOURCED } else { Grade::EXACT }, query: s.query.clone() };
    if sourced {
        p.cards.push(Card::new("properties", "The figures", Body::Rows(sides.iter().map(row).collect())));
    }
    let mut sources = vec![];
    for s in sides {
        p.reading.inherit(&s.reading);
        s.said.into_iter().for_each(|n| if !notes.contains(&n) && !p.reading.conventions.contains(&n) { notes.push(n) });
        s.cards.into_iter().for_each(|c| if let Body::Sources(v) = c.body { v.into_iter().for_each(|x| if !sources.contains(&x) { sources.push(x) }) });
    }
    if !notes.is_empty() { p.cards.push(Card::new("notes", "Notes", Body::Notes(notes))) }
    if !sources.is_empty() { p.cards.push(Card::new("sources", "Sources", Body::Sources(sources))) }
    p
}
/// The word that compares, the two things, and whether a yes or a no is wanted.
fn compared(t: &str) -> Option<(&'static Word, &'static str, bool, Vec<Vec<String>>)> {
    let t = &t.replace("weighs more ", "is heavier ").replace("weighs less ", "is lighter ").replace("more populous", "populous").replace("have more people than", "populous than").replace("have a larger population than", "populous than").replace("has more people", "is populous").replace("has the larger population", "is populous");
    let low = format!(" {} ", t.to_lowercase().replace([',', ':'], " "));
    let one = |all: &'static str| all.split('|').find(|w| !w.is_empty() && low.contains(&format!(" {w} ")));
    let (w, said, more) = WORDS.iter().find_map(|w| one(w.more).map(|s| (w, s, true)).or_else(|| one(w.less).map(|s| (w, s, false))))?;
    let find = |p: &[&str]| p.iter().map(|p| fits(t, &p.replace("CMP", said))).find(|v| !v.is_empty()).map(|v| v.into_iter().map(|c| c.into_iter().map(String::from).collect()).collect::<Vec<Vec<String>>>());
    if let Some(v) = find(&["(so) is|are|was|were * CMP than *", "(so) does|do * (weigh) CMP than *"]) {
        // "is 5 more than twice 2" compares nothing
        return Some((if low.contains(" weigh ") { &WORDS[7] } else { w }, if more { "more" } else { "less" }, true, v));
    }
    let v = find(&["(what|which|who) (one|planet|country|city|state|animal|river|mountain|building|metal) (is|are|was|weighs|has) (the) CMP * or|vs|versus *", "* or|vs|versus * (,) (what|which|who) (one) is|are CMP", "is|are * or * CMP"])?;
    Some((if low.contains(" weighs ") { &WORDS[7] } else { w }, if more { "more" } else { "less" }, false, v))
}
/// "a ton of feathers" beside "a ton of bricks": the stuff makes no difference to a weight.
fn bare(t: &str) -> &str {
    t.split_once(" of ").filter(|(a, _)| amount(a, &[]).and_then(|q| size(&q)).is_some_and(|q| q.1 == unit::made("kg"))).map_or(t, |x| x.0)
}
fn versus(text: &str, t: &str, ask: &mut Ask) -> Option<Page> {
    let (w, way, yes, ways) = compared(t)?;
    let word = if w.more == "populous" { "larger".to_string() } else if w.more.starts_with("heavier") { if way == "more" { "heavier" } else { "lighter" }.to_string() } else { t.split(' ').map(|x| x.trim_matches([',', ':']).to_lowercase()).find(|x| [w.more, w.less].iter().any(|l| l.split('|').any(|y| y == x))).unwrap_or(way.into()) };
    let weigh = w.of == ["kg"];
    let sides = |a: &str, b: &str, ask: &mut Ask| -> Option<(Side, Side)> {
        if [a, b].iter().any(|x| matches!(&x.to_lowercase()[..], "it" | "he" | "she" | "they" | "that" | "this" | "there" | "i" | "you" | "me")) {
            return None;
        }
        let (x, y) = if weigh { (bare(a), bare(b)) } else { (a, b) };
        if let (Some(mut x), Some(mut y)) = (Side::measure(x, w.of), Side::measure(y, w.of)) {
            (x.name, y.name) = (a.into(), b.into());
            return (x.dim == y.dim && (w.of.is_empty() || w.of.iter().any(|u| unit::unit(u).is_some_and(|u| u.dim == x.dim)))).then_some((x, y));
        }
        if weigh && [a, b].iter().any(|x| x.starts_with(|c: char| c.is_ascii_digit()) || x.starts_with("a ")) && [a, b].iter().all(|x| x.contains(" of ")) {
            return Some((heft(a, ask)?, heft(b, ask)?));
        }
        // A number stands for no thing that could be looked up
        let digits = |t: &str| t.starts_with(|c: char| c.is_ascii_digit());
        if digits(a) || digits(b) || !w.ask.iter().any(|_| !matches!(&word[..], "more" | "less")) {
            return None;
        }
        w.ask.iter().find_map(|(m, q)| {
            if *m == "density" {
                return Some((density(a, ask)?, density(b, ask)?));
            }
            let x = Side::thing(a, m, q, ask)?;
            Side::thing(b, m, q, ask).filter(|y| y.dim == x.dim).map(|y| (x, y))
        })
    };
    let (x, y) = ways.iter().filter(|c| c.len() == 2).take(4).find_map(|c| sides(&c[0], &c[1], ask))?;
    let (same, larger) = match (&x.exact, &y.exact) { (Some(a), Some(b)) => (a == b, a > b), _ => (x.at == y.at, x.at[0] > y.at[0]) };
    let (open, first) = (x.at[0] < y.at[1] && y.at[0] < x.at[1], larger == (way == "more"));
    let things = x.query.is_some();
    // Of two measures the first is said in the unit of the second
    let turned = |x: &Side, y: &Side| if x.unit == y.unit { x.name.clone() } else { format!("{} is {} {}", x.name, short(within(x.at[0], &y.unit).unwrap_or(f64::NAN)), y.unit) };
    let line = if same {
        if yes { "No, they are the same".to_string() } else { "Neither: they are the same".into() }
    } else if open {
        format!("Too close to tell: {} for {} and {} for {}, and the sources differ by more than that", x.shown, x.name, y.shown, y.name)
    } else if things && yes {
        format!("{}: {} for {}, {} for {}", if first { "Yes" } else { "No" }, x.shown, x.name, y.shown, y.name)
    } else if things {
        let (a, b) = if first { (&x, &y) } else { (&y, &x) };
        format!("{}: {}, against {} for {}", a.name, a.shown, b.shown, b.name)
    } else if yes {
        format!("{}{}", if first { "Yes" } else { "No" }, if x.unit == y.unit { String::new() } else { format!(": {}", turned(&x, &y)) })
    } else {
        format!("{}{}", if first { &x.name } else { &y.name }, if x.unit == y.unit { String::new() } else { format!(": {}", turned(&x, &y)) })
    };
    let read = if things { format!("which is {word} by {}: {} or {}", x.measure, x.name, y.name) } else if yes { format!("is {} {word} than {}", x.name, y.name) } else { format!("which is {word}: {} or {}", x.name, y.name) };
    let notes = match (x.measure, same && weigh && !things) {
        (_, true) if x.name != y.name => vec!["The same weight is the same weight, whatever it is made of. The lighter stuff only takes more room".into()],
        ("density", _) => vec!["Compared by density, which is the weight of equal volumes".to_string()],
        ("", _) => vec![],
        (m, _) => vec![format!("Compared by {m}")],
    };
    let why = if things { "The figures are sourced; which one is larger was worked out from them" } else { "Both were turned into the same unit" };
    Some(page(text, "Comparison", read, line, vec![x, y], why, notes))
}
fn density(name: &str, ask: &mut Ask) -> Option<Side> {
    let name = ["a solid piece of ", "a piece of ", "a block of ", "a solid ", "solid ", "a ", "an ", "the "].iter().find_map(|p| name.strip_prefix(p)).unwrap_or(name);
    // "a 500 kg/m3 block" says it itself
    if let Some(k) = name.find("kg/m").or_else(|| name.find("g/cm")) {
        let end = name[k..].find(' ').map_or(name.len(), |e| k + e);
        let own = Side::measure(&name[..end].replace("m3", "m^3"), &[]).filter(|s| s.dim == unit::made("kg m-3"))?;
        return Some(Side { name: name.into(), ..own });
    }
    if let Some(s) = Side::thing(name, "density", "density of {}", ask).filter(|s| s.dim == unit::made("kg m-3")) {
        return Some(s);
    }
    // The tables of food know what a litre of oil weighs. A litre of rice is mostly air, so only liquids are asked for there
    if !name.split(' ').any(|w| matches!(w, "oil" | "milk" | "honey" | "cream" | "syrup" | "vinegar" | "juice")) {
        return None;
    }
    let s = Side::thing(name, "density", "1 l of {} in g", ask).filter(|s| s.dim == unit::made("kg"))?;
    Some(Side { shown: format!("{} g per litre", short(s.at[0] * 1000.0)), at: s.at.map(|x| x * 1000.0), unit: "kg/m^3".into(), dim: unit::made("kg m-3"), ..s })
}
/// What "1 l of mercury" weighs.
fn heft(name: &str, ask: &mut Ask) -> Option<Side> {
    if let Some(s) = Side::measure(bare(name), &["kg"]).filter(|s| s.dim == unit::made("kg")) {
        return Some(Side { name: name.into(), ..s });
    }
    let (q, what) = name.split_once(" of ")?;
    let (v, dim) = size(&amount(q, &[])?)?;
    let s = density(what, ask).filter(|_| dim == unit::made("m3"))?;
    let at = s.at.map(|d| d * v);
    Some(Side { name: name.into(), shown: format!("{} kg", short(at[0])), at, unit: "kg".into(), dim: unit::made("kg"), measure: "weight", ..s })
}
/// "is titan a planet", "is europa a moon": what a thing in the sky is stands on its page.
fn sort(text: &str, t: &str, ask: &mut Ask) -> Option<Page> {
    const SORTS: &str = "planet|moon|star|comet|asteroid|galaxy|nebula";
    let c = fits(t, &format!("is|was (the) * a|an|still-a {SORTS}|dwarf-planet")).into_iter().next()?;
    let wanted = SORTS.split('|').find(|s| t.to_lowercase().ends_with(s))?;
    let dwarf = t.to_lowercase().ends_with("dwarf planet");
    let name = c[0];
    let planets = ["mercury", "venus", "earth", "mars", "jupiter", "saturn", "uranus", "neptune"];
    let (what, side) = if planets.contains(&&name.to_lowercase()[..]) { ("planet of the Sun".to_string(), vec![]) } else {
        let p = ask(&format!("what is {name}"));
        (p.answer.as_ref()?.lines.iter().find_map(|l| l.text.strip_prefix("what it is = ").map(String::from))?, p.cards)
    };
    let first = what.split([',', '(']).next().unwrap_or("").trim().to_lowercase();
    let small = first.starts_with("dwarf planet");
    let yes = if wanted == "planet" { dwarf == small && first.split(' ').any(|w| w == "planet") } else { first.split(' ').any(|w| w == wanted) };
    let name = name.split(' ').map(|w| { let mut c = w.chars(); c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect()) }).collect::<Vec<_>>().join(" ");
    let mut p = page(text, "Kind", format!("is {name} a {}{wanted}", if dwarf { "dwarf " } else { "" }), format!("{}: {name} is a {what}", if yes { "Yes" } else { "No" }), vec![], "What it is stands in the table", vec![]);
    if let Some(a) = &mut p.answer { a.grade = Grade::SOURCED; }
    p.cards.extend(side.into_iter().filter(|c| matches!(c.body, Body::Sources(_))));
    Some(p)
}
fn floats(text: &str, t: &str, ask: &mut Ask) -> Option<Page> {
    let c = fits(t, "(so) does|do|will|would|can * float|sink (in|on) (the) (water)").into_iter().chain(fits(t, "(so) does|do|will|would|can * float|sink in|on (the) *")).next()?;
    let x = density(c[0], ask)?;
    let below = match c.get(1) { Some(l) => Some(density(l, ask).filter(|l| l.at[0] == l.at[1])?), None => None };
    let (liquid, weight) = below.as_ref().map_or(("water".to_string(), WATER), |l| (l.name.clone(), l.at[0]));
    let up = x.at[0] < weight;
    // Too near to say, for water that is warm or salty
    if x.at.iter().any(|d| (*d < weight) != up || (d - weight).abs() < 0.03 * weight) {
        return None;
    }
    let sink = t.to_lowercase().contains(" sink");
    let line = format!("{}: {} is {} than {liquid}, with {} kg/m^3 against {}", if up != sink { "Yes" } else { "No" }, x.name, if up { "lighter" } else { "heavier" }, short(x.at[0]), short(weight));
    let mut notes = vec!["A solid piece floats if it is less dense than the liquid. A ship of steel floats because of the air inside of it".to_string()];
    if below.is_none() { notes.push("Compared with fresh water, of which a litre weighs a kilogram. Salt water is a little denser".into()) }
    Some(page(text, "Floating", format!("does {} {} {liquid}, by their densities", x.name, if sink { "sink in" } else { "float on" }), line, std::iter::once(x).chain(below).collect(), "The density is sourced; that the lighter of the two floats is the law of Archimedes", notes))
}
/// "density of olive oil", which the table of densities has not, but the one of food.
fn thick(text: &str, t: &str, ask: &mut Ask) -> Option<Page> {
    let c = fits(t, "(what) (is) (the) density of *").into_iter().next()?;
    let s = density(c[0], ask).filter(|s| s.at[0] == s.at[1])?;
    let line = format!("{} kg/m^3", short(s.at[0]));
    Some(page(text, "Density", format!("density of {}", s.name), line, vec![s], "Worked out from what a litre of it weighs, which is sourced", vec![]))
}
/// "how heavy is 1 m3 of gold", "volume of 5 kg of gold".
fn stuff(text: &str, t: &str, ask: &mut Ask) -> Option<Page> {
    let (t, wanted) = t.rsplit_once(" in ").and_then(|(a, u)| Some((a, u, unit::unit(u)?.dim))).map_or((t, None), |(a, u, d)| (a, Some((u, d))));
    let one = |p: &str| fits(t, p).into_iter().next().map(|c| c[0].to_string());
    let weigh = ["how heavy is|are *", "(what) (is) (the) weight|mass of *", "how much does|do|would * weigh", "what does|do|would * weigh"].iter().find_map(|p| one(p));
    let room = one("(what) (is) (the) volume of *").or_else(|| one("how big is|are *"));
    let asked = weigh.clone().or(room.clone()).or_else(|| wanted.map(|_| t.to_string()))?;
    let w: Vec<&str> = asked.split(' ').collect();
    // The longest beginning that is a measure
    let (n, q) = (1..w.len().min(5)).rev().find_map(|n| Some((n, amount(&w[..n].join(" "), &[])?)))?;
    let name = w[n..].join(" ");
    let name = name.strip_prefix("of ").unwrap_or(&name);
    let (v, dim) = size(&q)?;
    let (kg, m3) = (unit::made("kg"), unit::made("m3"));
    if !(dim == m3 && room.is_none() || dim == kg && weigh.is_none()) {
        return None;
    }
    let s = density(name, ask).filter(|s| s.at[0] == s.at[1])?;
    let (r, own) = if dim == m3 { (v * s.at[0], if v * s.at[0] < 1.0 { "g" } else { "kg" }) } else { (v / s.at[0], if v / s.at[0] < 1e-3 { "cm^3" } else if v / s.at[0] < 1.0 { "L" } else { "m^3" }) };
    let u = match wanted { Some((u, d)) if d == if dim == m3 { kg } else { m3 } => u, Some(_) => return None, None => own };
    let line = format!("{} {u}", short(within(r, u)?));
    let amount = w[..n].join(" ");
    let mut p = page(text, if dim == m3 { "Weight" } else { "Volume" }, format!("{} of {amount} of {name}, from its density", if dim == m3 { "weight" } else { "volume" }), line, vec![s], "Worked out from the density, which is sourced", vec!["Rounded to four digits. The density is that of a solid piece without gaps".into()]);
    if let Some(a) = &mut p.answer { a.value = Some(unit::quantity(Expr::real(within(r, u)?), u)); }
    Some(p)
}
/// "how many people live in the capital of france": the name of the town first, and then the question about it.
fn capital(text: &str, t: &str, ask: &mut Ask) -> Option<Page> {
    let (front, land) = t.split_once(" the capital of ").filter(|(f, l)| f.contains(' ') && !l.contains([',', '?']))?;
    let of = ask(&format!("capital of {land}"));
    let [town] = &of.answer.as_ref()?.lines[..] else { return None };
    let mut q = ask(&format!("{front} {}", town.text));
    q.answer.as_ref()?;
    q.query = text.trim().into();
    q.reading.conventions.push(format!("The capital of {land} is {}", town.text));
    q.reading.inherit(&of.reading);
    Some(q)
}
/// "how old was mozart when he wrote the magic flute": the day of the one is a question, and the age on that day another.
fn age(text: &str, t: &str, ask: &mut Ask) -> Option<Page> {
    let low = t.to_lowercase();
    let made = "how old was|were * when he|she|they (first) wrote|painted|composed|made|directed|published|built|finished|created|released *";
    let (who, about) = fits(&low, made).first().map(|c| (c[0].to_string(), format!("when was {} made", c[1])))
        .or_else(|| fits(&low, "how old was|were * when he|she|they (first) became *").first().map(|c| (c[0].to_string(), format!("when did {} become {}", c[0], c[1]))))?;
    let p = ask(&about);
    let lines = &p.answer.as_ref()?.lines;
    let year = |t: &str| t.split(|c: char| !c.is_ascii_digit()).find(|w| w.len() == 4).and_then(|w| w.parse::<u32>().ok());
    // Two works of one name leave it open; of two terms of office the first is meant, and of a term its first day
    let line = if about.starts_with("when was") { Some(lines).filter(|l| l.len() == 1)?.first()? } else { lines.iter().filter(|l| year(&l.text).is_some()).min_by_key(|l| year(&l.text))? };
    let day = line.text.rsplit(" = ").next()?.split(" to ").next()?.trim().trim_start_matches("since ");
    if day.starts_with("between") || day.contains(" or ") {
        return None;
    }
    let mut q = ask(&format!("how old was {who} {} {day}", if day.contains(' ') && day.starts_with(|c: char| c.is_ascii_digit()) { "on" } else { "in" }));
    q.answer.as_ref()?;
    q.query = text.trim().into();
    q.reading.conventions.push(format!("{}: {}", p.reading.text, line.text));
    q.reading.inherit(&p.reading);
    Some(q)
}

/// The page, if this is such a question and both sides are known.
pub fn read(text: &str, ask: &mut Ask) -> Option<Page> {
    let t = text.trim().trim_end_matches(['?', '.', '!', ' ']);
    if t.len() > 200 || t.contains(['\n', '[', '{', '=', '"']) {
        return None;
    }
    versus(text, t, ask).or_else(|| floats(text, t, ask)).or_else(|| stuff(text, t, ask)).or_else(|| sort(text, t, ask)).or_else(|| thick(text, t, ask)).or_else(|| age(text, t, ask)).or_else(|| capital(text, t, ask))
}
