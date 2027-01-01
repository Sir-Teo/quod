//! Two named parts of a whole: the ratio of red to blue is 2 to 3 and there are 30, a mixture is 3 parts water and 1 part syrup, there
//! are 4 more girls than boys. One amount is told, of a part or of the whole, and another one is wanted. Each word has to have its place.
use crate::found::{Found, Reply};
use crate::page::*;
use crate::words::fits;
use quod_area::unit;
use quod_expr::Expr;
use quod_num::Rat;

/// Names of the two parts behind their places in the pattern, and the two numbers of the ratio
const RATIOS: &[(&str, [usize; 4])] = &[
    ("(the) ratio of * to|and * is|equals|as # to #", [0, 1, 2, 3]),
    ("(the) ratio between * and * is|equals # to #", [0, 1, 2, 3]),
    ("* and * are (mixed) in the|a ratio (of) # to #", [0, 1, 2, 3]),
    ("* and * are mixed|shared|combined # to #", [0, 1, 2, 3]),
    ("a|an|the|this|my * is|has|contains|needs|takes # part|parts (of) * and|to|with|for # part|parts (of) *", [2, 4, 1, 3]),
    ("(i) mix # part|parts (of) * and|to|with # part|parts (of) *", [1, 3, 0, 2]),
    ("# part|parts (of) * are|is mixed with # part|parts (of) *", [1, 3, 0, 2]),
];
/// One more than the other: the names and the difference
const MORE: &[(&str, [usize; 3], bool)] = &[
    ("there are # more * than *", [1, 2, 0], true), ("there are # fewer|less * than *", [1, 2, 0], false),
    ("it has # more * than *", [1, 2, 0], true), ("it has # fewer|less * than *", [1, 2, 0], false),
];
/// An amount and what it counts, which may be empty
const AMOUNTS: &[&str] = &[
    "there are|is # (*) in-total|altogether|in-all", "there are|is # (*)", "in a|an|the * of # (*)", "we|i have|need|want|make # (*) in-total|altogether|in-all", "we|i have|need|want|make # (*)", "in # (*)", "for # (*)", "together there are # (*)",
];
/// What is wanted, and behind it perhaps the amount that is told
const ASKED: &[&str] = &[
    "how many|much (*) are|is there in # (*)", "how many|much (*) are|is in # (*)", "how many|much (*) are|is there", "how many|much are|is *", "how many|much of them are *", "how many|much (*) do|does i|we|it need|have|take for # (*)", "how many|much (*) do|does i|we|it need|have|take",
    "how many|much (*) are|is needed", "how many|much (*) are|is needed for # (*)",
];
enum Kind { Ratio(Rat, Rat), More(Rat) }

fn name(t: &str) -> String {
    let t = t.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
    let t = t.strip_prefix("the ").unwrap_or(&t);
    t.to_string()
}
fn stem(t: &str) -> String { name(t).split(' ').map(|w| w.strip_suffix("s").unwrap_or(w)).collect::<Vec<_>>().join(" ") }
/// The clauses, with 2:3 said as 2 to 3
fn clauses(t: &str) -> Vec<String> {
    let digit = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
    let c: Vec<char> = t.chars().collect();
    let mut s = String::new();
    for (k, x) in c.iter().enumerate() {
        match x {
            ':' if k > 0 && digit(c.get(k - 1).copied()) && digit(c.get(k + 1).copied()) => s += " to ",
            '.' | ',' | ';' | '?' if !digit(c.get(k + 1).copied()) => s += "\n",
            x => s.push(*x),
        }
    }
    let s = [" and there are ", " and there is ", " and we have ", " and i have "].iter().fold(s, |s, w| s.replace(w, &format!("\n{}", &w[5..])));
    // "In a class of 28 there are 4 more girls than boys"
    let s = s.lines().flat_map(|l| { let l = l.trim(); let low = l.to_lowercase(); match low.find(" there are ").filter(|_| low.starts_with("in a") || low.starts_with("in the")) { Some(k) if low.len() == l.len() => vec![l[..k].to_string(), l[k + 1..].to_string()], _ => vec![l.to_string()] } }).filter(|l| !l.is_empty()).collect::<Vec<_>>();
    s.into_iter().map(|l| l.strip_prefix("and ").map(str::to_string).unwrap_or(l)).collect()
}
struct Told { kind: Kind, names: [String; 2] }
fn told(c: &str) -> Option<Told> {
    let short = |t: &str| !t.is_empty() && t.split(' ').count() < 4 && !t.contains(|c: char| c.is_ascii_digit());
    let num = |t: &str| Rat::parse(t).filter(|x| !x.is_neg() && !x.is_zero());
    for (p, at) in RATIOS {
        for g in fits(c, p) {
            // The pattern "a * is" gives one piece more in front
            let g: Vec<&str> = if p.starts_with("a|an|the|this") { g[1..].to_vec() } else { g };
            let at = if p.starts_with("a|an|the|this") { [1, 3, 0, 2] } else { *at };
            if let (true, true, Some(a), Some(b)) = (short(g[at[0]]), short(g[at[1]]), num(g[at[2]]), num(g[at[3]])) { return Some(Told { kind: Kind::Ratio(a, b), names: [name(g[at[0]]), name(g[at[1]])] }) }
        }
    }
    for (p, at, more) in MORE {
        for g in fits(c, p) {
            if let (true, true, Some(d)) = (short(g[at[0]]), short(g[at[1]]), num(g[at[2]])) { return Some(Told { kind: Kind::More(if *more { d } else { -d }), names: [name(g[at[0]]), name(g[at[1]])] }) }
        }
    }
    None
}
/// Which amount is told: of the first part, of the second one or of both. And its unit.
struct Amount { of: usize, n: Rat, unit: String }
fn amount(n: &str, what: &str, names: &[String; 2]) -> Option<Amount> {
    let n = Rat::parse(n).filter(|x| !x.is_neg() && !x.is_zero())?;
    let w = name(what);
    let (unit, rest) = match w.split_once(" of ") { Some((u, r)) if unit::unit(u).is_some() => (u.to_string(), r.to_string()), _ if unit::unit(&w).is_some_and(|_| w != "people") => (w.clone(), String::new()), _ => (String::new(), w.clone()) };
    if rest.split(' ').count() > 2 || rest.split(' ').any(|x| matches!(x, "more" | "fewer" | "less" | "than" | "times" | "of" | "other" | "each" | "extra")) { return None }
    let of = names.iter().position(|x| stem(x) == stem(&rest)).unwrap_or(2);
    Some(Amount { of, n, unit })
}
/// "My rent is 800, which is 32% of my income. What is my income?": an amount with a name, and its share of another one with a name.
fn share(t: &str) -> Reply {
    let c = clauses(t);
    let (ask, rest) = c.split_last()?;
    if !t.contains('%') || !(1..=3).contains(&rest.len()) { return None }
    let (mut own, mut share) = (vec![], None);
    let mut last = String::new();
    let plain = |t: &str| !t.is_empty() && t.split(' ').count() < 4 && !t.contains(|c: char| c.is_ascii_digit()) && !t.split(' ').any(|w| matches!(w, "of" | "more" | "less" | "than" | "and" | "not" | "each" | "every" | "per"));
    // "My" and "the" before a name
    let bare = |t: &str| { let n = name(t); ["my ", "our ", "his ", "her ", "their ", "your ", "a ", "an "].iter().find_map(|p| n.strip_prefix(p)).unwrap_or(&n).to_string() };
    let percent = |t: &str| t.strip_suffix('%').and_then(Rat::parse).filter(|x| !x.is_neg() && !x.is_zero()).map(|x| &x / &Rat::from(100));
    for c in rest {
        // "My rent of 800 is 32% of my income" and "my rent is 800 which is 32% of my income"
        let both = fits(c, "* is # which|that|and is # of *").into_iter().chain(fits(c, "* of # is # of *")).find(|g| plain(&bare(g[0])) && plain(&bare(g[3])) && percent(g[2]).is_some() && Rat::parse(g[1]).is_some());
        if let Some(g) = both {
            own.push((bare(g[0]), Rat::parse(g[1])?));
            if share.replace((bare(g[0]), percent(g[2])?, bare(g[3]))).is_some() { return None }
        } else if let Some(g) = fits(c, "* is # of *").into_iter().find(|g| percent(g[1]).is_some()) {
            let from = if matches!(name(g[0]).as_str(), "which" | "that" | "this" | "it") { last.clone() } else { bare(g[0]) };
            if !plain(&from) || !plain(&bare(g[2])) || share.replace((from, percent(g[1])?, bare(g[2]))).is_some() { return None }
        } else {
            let g = fits(c, "* is #").into_iter().next()?;
            let n = Rat::parse(g[1])?;
            last = bare(g[0]);
            if !plain(&last) { return None }
            own.push((last.clone(), n));
        }
    }
    let ((x, p, y), [(z, n)]) = (share?, own.as_slice()) else { return None };
    let want = fits(ask, "what|how-much|how-high|how-large is *").into_iter().next().map(|g| bare(g[0]))?;
    let (v, how) = if *z == x && want == y { (n / &p, "/") } else if *z == y && want == x { (n * &p, "*") } else { return None };
    if x == y { return None }
    let show = |r: &Rat| crate::found::short(&Expr::rat(r.clone()), 10);
    let line = show(&v);
    Some(Ok(Found::new("Word problems", format!("{x} is {}% of {y}, and {z} is {}", show(&(&p * &Rat::from(100))), show(n))).answer(&crate::found::capital(&want), vec![line.as_str().into()], Grade::EXACT, "Every word and every number has its place in the working").value(&Expr::rat(v)).steps(vec![Step::new(crate::found::capital(&want), format!("{} {how} {} = {line}", show(n), show(&p)))])))
}
pub(super) fn read(t: &str) -> Reply {
    if t.len() < 240 && t.contains(" of ") { if let Some(r) = share(t) { return Some(r) } }
    if t.len() > 240 || !t.contains(|c: char| c.is_ascii_digit()) { return None }
    let low = t.to_lowercase();
    if !["ratio", "part", "more", "fewer", "less", "mixed"].iter().any(|w| low.contains(w)) { return None }
    let c = clauses(t);
    if !(2..=4).contains(&c.len()) { return None }
    let (ask, rest) = c.split_last()?;
    let mut all = rest.iter().filter_map(|c| told(c));
    let (x, None) = (all.next()?, all.next()) else { return None };
    let mut amounts: Vec<Amount> = vec![];
    for c in rest.iter().filter(|c| told(c).is_none()) {
        let g = AMOUNTS.iter().find_map(|p| fits(c, p).into_iter().next().map(|g| (p, g)))?;
        let (n, what) = if g.0.starts_with("in a|an") { (g.1[1], if g.1[2].is_empty() { "" } else { g.1[2] }) } else { (g.1[0], g.1[1]) };
        amounts.push(amount(n, what, &x.names)?);
    }
    let mut want = None;
    for p in ASKED {
        for g in fits(ask, p) {
            let Some(k) = x.names.iter().position(|n| !g[0].is_empty() && stem(n) == stem(g[0])).or((g[0].is_empty() && !p.contains("are|is *")).then_some(2)) else { continue };
            if g.len() > 1 { amounts.push(amount(g[1], g[2], &x.names)?) }
            want = Some(k);
            break;
        }
        if want.is_some() { break }
    }
    let (want, [a]) = (want?, amounts.as_slice()) else { return None };
    if a.of == want { return None }
    let two = Rat::from(2);
    // The parts and the whole
    let parts: [Rat; 3] = match &x.kind {
        Kind::Ratio(p, q) => { let k = &a.n / &[p.clone(), q.clone(), p + q][a.of]; [&k * p, &k * q, &k * &(p + q)] }
        Kind::More(d) => { let p = match a.of { 0 => a.n.clone(), 1 => &a.n + d, _ => &(&a.n + d) / &two }; [p.clone(), &p - d, &(&p + &p) - d] }
    };
    let (n1, n2) = (&x.names[0], &x.names[1]);
    if parts.iter().any(|p| p.is_neg()) { return Some(Err(format!("This does not fit: there would be fewer than 0 {}", if parts[0].is_neg() { n1 } else { n2 }))) }
    let counted = a.unit.is_empty() && !ask.to_lowercase().starts_with("how much");
    if counted && parts.iter().any(|p| !p.is_int()) { return Some(Err(format!("This does not come out even: there would be {} {n1} and {} {n2}", parts[0], parts[1]))) }
    let u = if a.unit.is_empty() { String::new() } else { format!(" {}", a.unit) };
    let named = |k: usize| if k == 2 { "both together".to_string() } else { x.names[k].clone() };
    let of = |k: usize| if k == 2 { "the whole".to_string() } else { x.names[k].clone() };
    let show = |r: &Rat| crate::found::short(&Expr::rat(r.clone()), 10);
    let steps = match &x.kind {
        Kind::Ratio(p, q) => vec![
            Step::new("Parts in all", format!("{} + {} = {}", show(p), show(q), show(&(p + q)))),
            Step::new("One part", format!("{}{u} / {} = {}{u}", show(&a.n), show(&[p.clone(), q.clone(), p + q][a.of]), show(&(&parts[2] / &(p + q))))),
            Step::new(named(want), format!("{} * {}{u} = {}{u}", show(&[p.clone(), q.clone(), p + q][want]), show(&(&parts[2] / &(p + q))), show(&parts[want]))),
        ],
        Kind::More(d) => vec![Step::new("Check", format!("{} + {} = {}, and {} - {} = {}", show(&parts[0]), show(&parts[1]), show(&parts[2]), show(&parts[0]), show(&parts[1]), show(d)))],
    };
    let v = Expr::rat(parts[want].clone());
    let read = match &x.kind { Kind::Ratio(p, q) => format!("{n1} to {n2} as {} to {}, {} is {}{u}", show(p), show(q), of(a.of), show(&a.n)), Kind::More(d) => format!("{} {} {n1} than {n2}, {} is {}", show(&d.abs()), if d.is_neg() { "fewer" } else { "more" }, of(a.of), show(&a.n)) };
    let f = Found::new("Word problems", read).answer(&crate::found::capital(&named(want)), vec![show(&parts[want]).as_str().into()], Grade::EXACT, "Every word and every number has its place in the working").value(&v);
    Some(Ok(f.unit(&a.unit).steps(steps)))
}
#[cfg(test)]
mod tests {
    use super::*;
    fn say(t: &str) -> String { read(t).map_or("none".into(), |r| r.map_or_else(|_| "refused".into(), |f| { let a = f.answer.expect("an answer"); format!("{} {}", a.lines[0].text, a.unit.unwrap_or_default()).trim().to_string() })) }
    #[test]
    fn a_share_with_a_name() {
        for (q, a) in [
            ("My rent is 800 which is 32% of my income. What is my income?", "2500"), ("My rent is 32% of my income. My income is 2500. What is my rent?", "800"), ("My rent is 800. This is 32% of my income. How high is my income?", "2500"),
            ("My rent of 800 is 32% of my income. How much is my income?", "2500"), ("The tax is 45, which is 15% of the price. What is the price?", "300"),
            ("My rent is 800 which is 32% of my income. What is my rent?", "none"), ("My rent is 800 which is 32% of my income. What is my tax?", "none"), ("My rent is 800. My tax is 32% of my income. What is my income?", "none"), ("My rent is 800 more than 32% of my income. What is my income?", "none"),
        ] { assert_eq!(say(q), a, "{q}") }
    }
    #[test]
    fn named_parts() {
        for (q, a) in [
            ("The ratio of red to blue is 2:3 and there are 30 balls. How many are red?", "12"), ("The ratio of red to blue is 2:3 and there are 30 red. How many blue are there?", "45"),
            ("The ratio of boys to girls is 3 to 5. There are 40 children. How many girls are there?", "25"), ("The ratio of cats to dogs is 3:4. There are 12 cats. How many dogs are there?", "16"), ("The ratio of cats to dogs is 3:4. There are 12 dogs. How many are there?", "21"),
            ("A mixture is 3 parts water and 1 part syrup. How much syrup is in 2 litres?", "0.5 litres"), ("Mix 1 part cement with 4 parts sand. How much sand is needed for 30 kg of cement?", "120 kg"),
            ("In a class of 28 there are 4 more girls than boys. How many girls are there?", "16"), ("There are 28 children. There are 4 fewer girls than boys. How many girls are there?", "12"), ("There are 7 more cats than dogs. There are 12 dogs. How many cats are there?", "19"),
            // A wrong fit is said, and what has more in it is left
            ("In a class of 27 there are 4 more girls than boys. How many girls are there?", "refused"), ("The ratio of red to blue is 2:3 and there are 31 balls. How many are red?", "refused"), ("In a class of 3 there are 4 more girls than boys. How many boys are there?", "refused"),
            ("The ratio of red to blue is 2:3 and there are 30 more blue. How many are red?", "none"), ("The ratio of red to blue is 2:3 and there are 30 balls. How many are green?", "none"), ("The ratio of red to blue is 2:3 and there are 30 balls. 5 are lost. How many are red?", "none"),
            ("The ratio of red to blue is 2:3. How many are red?", "none"), ("There are 4 more girls than boys. How many girls are there?", "none"), ("The ratio of red to blue is 2:3 and there are 30 red. How many are red?", "none"),
        ] { assert_eq!(say(q), a, "{q}") }
    }
}
