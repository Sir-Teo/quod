//! A question inside another one: "derivative of x^3 as python code", "population of france plus population of spain", "double the
//! distance from london to paris". The inner one is asked first, and its value stands in its place in the outer one. If either
//! has no answer, or one of several lines, nothing is said here.
use crate::versus::{page, short, within, Ask, Side};
use quod_area::unit;
use quod_ask::{fits, Body, Card, Grade, Page, Step};

/// The beginnings of questions whose answer is one number or one formula
const ONE: &[&str] = &[
    "derivative of ", "second derivative of ", "integral of ", "antiderivative of ", "sum of ", "product of ", "square of ", "cube of ", "square root of ", "cube root of ", "determinant of ", "inverse of ", "transpose of ", "factorial of ", "gcd of ", "lcm of ", "mean of ",
    "median of ", "expansion of ", "difference of ", "difference between ", "quotient of ", "solution of ", "limit of ", "laplace transform of ", "factorization of ", "greatest common divisor of ", "least common multiple of ", "number of ", "area of ", "volume of ",
    "partial fractions of ", "product rule of ", "gradient of ", "trace of ", "rank of ", "standard deviation of ", "variance of ", "remainder of ", "reciprocal of ", "simplification of ", "first ",
];
/// What is asked of a value. The words and how they are asked once the value is known
const OUTER: &[(&str, &str)] = &[
    ("derivative of ", "derivative of $"), ("second derivative of ", "second derivative of $"), ("integral of ", "integral of $"), ("antiderivative of ", "integral of $"), ("square root of ", "sqrt($)"), ("cube root of ", "cube root of $"), ("square of ", "($)^2"), ("cube of ", "($)^3"),
    ("plot of ", "plot $"), ("plot ", "plot $"), ("graph of ", "plot $"), ("graph ", "plot $"), ("draw ", "plot $"), ("factor ", "factor $"), ("simplify ", "simplify $"), ("expand ", "expand $"), ("differentiate ", "derivative of $"), ("integrate ", "integral of $"),
    ("maximum of ", "maximum of $"), ("minimum of ", "minimum of $"), ("4th root of ", "($)^(1/4)"), ("fourth root of ", "($)^(1/4)"), ("5th root of ", "($)^(1/5)"), ("fifth root of ", "($)^(1/5)"),
    ("prime factors of ", "prime factors of $"), ("factorial of ", "($)!"), ("reciprocal of ", "1/($)"), ("determinant of ", "determinant of $"), ("inverse of ", "inverse of $"), ("transpose of ", "transpose of $"), ("sum of the digits of ", "sum of the digits of $"),
    ("laplace transform of ", "laplace transform of $"), ("fourier transform of ", "fourier transform of $"), ("log of ", "log($)"), ("logarithm of ", "log($)"), ("sine of ", "sin($)"), ("cosine of ", "cos($)"), ("roots of ", "roots of $"), ("trace of ", "trace of $"), ("eigenvalues of ", "eigenvalues of $"), ("average of ", "mean of $"), ("mean of ", "mean of $"), ("median of ", "median of $"), ("sum of ", "total of $"),
];
const LANGUAGES: [&str; 12] = ["python", "latex", "tex", "c", "c++", "java", "javascript", "rust", "fortran", "matlab", "julia", "mathml"];

/// The answer of a question that has one line and stands on its own
fn one(q: &str, ask: &mut Ask) -> Option<Page> {
    let p = ask(q);
    p.answer.as_ref().filter(|a| a.lines.len() == 1 && p.problem.is_none() && p.reading.corrected.is_empty() && a.conditions.is_empty())?;
    Some(p)
}
/// Its value as a formula that can stand in another question. A number that was rounded cannot.
fn formula(p: &Page) -> Option<String> {
    let a = p.answer.as_ref()?;
    let v = a.value.clone()?;
    // y[x] == Exp[x], x -> 2
    let v = match v.args_of("Equal").or_else(|| v.args_of("Rule")) { Some([_, r]) => r.clone(), _ => v };
    let ok = a.unit.is_none() && !matches!(a.grade, Grade::SOURCED | Grade::DERIVED | Grade::ESTIMATE | Grade::UNVERIFIED | Grade::NO_CLAIM) && !v.any(&mut |t| t.as_real().is_some() || matches!(t.head_name(), Some("Quantity" | "Rule" | "Equal" | "Graphics" | "Association" | "Failure")) || t.as_str().is_some());
    ok.then(|| v.to_string())
}
/// The same as people type it, because a sentence is read that way: "2*Sin[x]" is "2*sin(x)"
fn spoken(v: &str) -> String {
    if v.contains(['{', '"', '#', '&']) { return v.into() }
    let (mut out, mut name) = (String::new(), String::new());
    for c in v.chars() {
        if c.is_alphabetic() { name.push(c); continue }
        out += &if c == '[' { if name == "Log" { "ln".into() } else { name.to_lowercase() } } else { name.clone() };
        name.clear();
        out.push(match c { '[' => '(', ']' => ')', c => c });
    }
    out + &name
}
/// The outer page, with the inner question as its first step
fn around(text: &str, mut p: Page, read: String, inner: &Page) -> Option<Page> {
    p.answer.as_ref().map(|_| ()).or_else(|| p.cards.first().map(|_| ()))?;
    if p.problem.is_some() { return None }
    let line = inner.answer.as_ref()?.lines.first()?.clone();
    p.query = text.trim().into();
    p.reading.text = read;
    let first = Step::new(format!("The inner question: {}", inner.reading.text), line);
    match p.cards.iter_mut().find_map(|c| if let Body::Steps(v) = &mut c.body { Some(v) } else { None }) {
        Some(v) => v.insert(0, first),
        None => p.cards.push(Card::new("steps", "Steps", Body::Steps(vec![first]))),
    }
    let weak = |g: &Grade| g.kernel() != quod_kernel::Grade::Proved;
    // A chain is as strong as its weakest answer
    if let (Some(a), Some(b)) = (&mut p.answer, &inner.answer) {
        if weak(&b.grade) && !weak(&a.grade) { (a.grade, a.reason) = (b.grade, b.reason.clone()) }
    }
    p.reading.conventions.extend(inner.reading.conventions.iter().cloned());
    p.reading.inherit(&inner.reading);
    Some(p)
}
fn the(t: &str) -> &str {
    ["what is ", "whats ", "what's ", "find ", "calculate ", "compute "].iter().find_map(|p| t.strip_prefix(p)).unwrap_or(t).trim_start_matches("the ")
}
fn is_one(t: &str) -> bool {
    let t = the(t).to_lowercase();
    ONE.iter().any(|h| t.starts_with(h)) || t.starts_with("solve ")
}
/// "derivative of x^3 as python code"
fn written(text: &str, t: &str, ask: &mut Ask) -> Option<Page> {
    let w: Vec<&str> = t.split(' ').collect();
    let k = w.iter().rposition(|x| matches!(*x, "as" | "in" | "to"))?;
    let tail: Vec<String> = w[k + 1..].iter().filter(|x| !matches!(**x, "a" | "code" | "function" | "expression" | "format" | "notation" | "syntax")).map(|x| x.to_lowercase()).collect();
    let [lang] = &tail[..] else { return None };
    LANGUAGES.contains(&&**lang).then_some(())?;
    let q = w[..k].join(" ");
    let q = ["write ", "convert ", "give me ", "show "].iter().find_map(|p| q.strip_prefix(p)).unwrap_or(&q).to_string();
    if !is_one(&q) && !q.to_lowercase().starts_with("differentiate ") && !q.to_lowercase().starts_with("integrate ") { return None }
    let inner = one(&q, ask)?;
    let v = formula(&inner)?;
    let p = ask(&if matches!(&**lang, "latex" | "tex") { format!("latex of {v}") } else { format!("{v} as {lang} code") });
    around(text, p, format!("{}, which is {v}, written in {lang}", inner.reading.text), &inner)
}
/// "square root of the sum of 9 and 16", "the derivative of the integral of x^2", "is the 10th fibonacci number prime"
fn chained(text: &str, t: &str, ask: &mut Ask) -> Option<Page> {
    let t = the(t);
    let low = t.to_lowercase();
    if let Some((q, end)) = low.strip_prefix("is ").and_then(|r| [" a prime number", " a prime", " prime", " even", " odd", " a perfect square", " a square number"].iter().find_map(|e| Some((r.strip_suffix(e)?, *e)))) {
        let name = the(q);
        if !is_one(name) && !name.ends_with(" number") { return None }
        let inner = one(name, ask)?;
        let v = formula(&inner).filter(|v| v.bytes().all(|b| b.is_ascii_digit()))?;
        return around(text, ask(&format!("is {v}{end}")), format!("is {v}{end}, where {v} is the {}", inner.reading.text), &inner);
    }
    // "is the derivative of x^2 equal to 2x"
    if let Some(c) = fits(t, "is (the) * equal|identical to *").into_iter().next().filter(|c| is_one(c[0])) {
        let inner = one(c[0], ask)?;
        let v = formula(&inner)?;
        return around(text, ask(&format!("is {} = {}", spoken(&v), c[1])), format!("is {v} = {}, where {v} is the {}", c[1], inner.reading.text), &inner);
    }
    let (h, to) = OUTER.iter().filter(|(h, _)| low.starts_with(h)).max_by_key(|(h, _)| h.len())?;
    let q = the(t[h.len()..].trim());
    if !is_one(q) { return None }
    let inner = one(q, ask)?;
    let v = formula(&inner)?;
    let p = ask(&to.replace('$', &if to.contains("($)") || to.starts_with("plot") || v.starts_with('{') { spoken(&v) } else { format!("({})", spoken(&v)) }));
    // "plot*Cos[x]" is a word taken for a letter
    if p.answer.as_ref().and_then(|a| a.value.as_ref()).is_some_and(|x| x.variables().iter().any(|n| to.split(' ').any(|w| n.to_string() == w))) { return None }
    around(text, p, format!("{}{}, which is {v}", h, inner.reading.text), &inner)
}
/// "solve the derivative of x^3 - 12x = 0", and "the factorial of 5 divided by the factorial of 3"
fn joined(text: &str, t: &str, ask: &mut Ask) -> Option<Page> {
    if let Some(c) = fits(t, "solve|solutions-of (the) * = *").into_iter().next().filter(|c| is_one(c[0]) && !c[1].contains('=')) {
        let inner = one(c[0], ask)?;
        let v = formula(&inner)?;
        return around(text, ask(&format!("solve {} = {}", spoken(&v), c[1])), format!("solve {v} = {}, where {v} is the {}", c[1], inner.reading.text), &inner);
    }
    let (c, sign) = [("divided-by", '/'), ("times|multiplied-by", '*'), ("plus", '+'), ("minus", '-')].iter().find_map(|(w, s)| Some((fits(t, &format!("(what) (is) (the) * {w} (the) *")).into_iter().find(|c| is_one(c[0]) && is_one(c[1]))?, *s)))?;
    // Of three parts it would be open which two belong together
    if ["divided by", "times", "multiplied by", "plus", "minus"].iter().any(|w| c.iter().any(|x| x.to_lowercase().contains(&format!(" {w} ")))) { return None }
    let (a, b) = (one(c[0], ask)?, one(c[1], ask)?);
    let (x, y) = (formula(&a)?, formula(&b)?);
    let mut p = around(text, ask(&format!("({}) {sign} ({})", spoken(&x), spoken(&y))), format!("({x}) {sign} ({y}): {} and {}", a.reading.text, b.reading.text), &b)?;
    p.reading.inherit(&a.reading);
    if let (Some(to), Some(from)) = (&mut p.answer, &a.answer) {
        if from.grade.kernel() != quod_kernel::Grade::Proved && to.grade.kernel() == quod_kernel::Grade::Proved { (to.grade, to.reason) = (from.grade, from.reason.clone()) }
    }
    Some(p)
}
const LARGEST: [&str; 5] = ["largest ", "biggest ", "smallest ", "most populous ", "least populous "];
/// "population density of the largest country": the words behind "of the" name one country, and it is asked for first
fn outmost(text: &str, t: &str, ask: &mut Ask) -> Option<Page> {
    let (m, which) = superlative(t)?;
    let list = ask(which);
    let line = list.answer.as_ref()?.lines.first()?.text.clone();
    let (name, _) = line.split_once(": ").filter(|(n, _)| !n.contains(|c: char| c.is_ascii_digit()))?;
    let m = the(m);
    let mut p = ask(&format!("{m} of {name}"));
    p.query = text.trim().into();
    // Without a figure for this country another reader would take the largest or smallest figure of all countries
    if let Some(x) = &mut p.problem {
        x.message = format!("The {which} is {line}. {}", x.message);
        return Some(p);
    }
    p.answer.as_ref()?;
    p.reading.text = format!("{}, the {which}", p.reading.text);
    p.reading.conventions.push(format!("The {which} is {line}"));
    p.reading.inherit(&list.reading);
    Some(p)
}
fn superlative(t: &str) -> Option<(&str, &str)> {
    let (k, _) = t.match_indices(" of the ").last()?;
    let (m, which) = (t[..k].trim(), t[k + 8..].trim());
    let low = which.to_lowercase();
    let of = LARGEST.iter().find_map(|l| low.strip_prefix(l))?;
    (of == "country" || of.starts_with("country in ") || of.starts_with("country by ")).then_some((m, which)).filter(|x| !x.0.is_empty())
}
/// What is known of a thing, with its unit
fn known(q: &str, ask: &mut Ask) -> Option<Side> {
    let q = q.trim();
    Side::measure(q, &[]).or_else(|| Side::thing(q, if q.contains("population") || q.contains("people") { "population" } else { "" }, "{}", ask))
}
const PARTS: &[(&str, f64)] = &[("double ", 2.0), ("twice ", 2.0), ("triple ", 3.0), ("three times ", 3.0), ("four times ", 4.0), ("five times ", 5.0), ("ten times ", 10.0), ("half of ", 0.5), ("half ", 0.5), ("a third of ", 1.0 / 3.0), ("one third of ", 1.0 / 3.0), ("a quarter of ", 0.25), ("a tenth of ", 0.1)];
fn part(t: &str) -> Option<(&'static str, f64, &str)> {
    let t = the(t);
    let low = t.to_lowercase();
    PARTS.iter().find(|p| low.starts_with(p.0)).map(|p| (p.0, p.1, t[p.0.len()..].trim()))
}
/// Would a reader that skips the first word answer something else?
pub fn first(t: &str) -> bool {
    let t = t.trim();
    superlative(t.trim_end_matches(['?', '.', '!'])).is_some() || part(t).is_some_and(|(_, _, r)| r.to_lowercase().starts_with("the "))
}
/// The amount in its unit, and both ends of it where the sources differ
fn amount(at: [f64; 2], s: &Side) -> Option<String> {
    let crowd = s.measure == "population";
    // Heads are counted in hundredths there, because they have no unit
    let one = |v: f64| Some(short(if crowd { (v * 100.0).round() } else { within(v, &s.unit)? }));
    let unit = if crowd { "people" } else { &s.unit };
    let (a, b) = (one(at[0])?, one(at[1])?);
    Some(if a == b { format!("about {a} {unit}") } else { format!("between {a} and {b} {unit}") })
}
/// "double the distance from london to paris"
fn times(text: &str, t: &str, ask: &mut Ask) -> Option<Page> {
    // "speed of light divided by 3"
    let behind = || {
        let (q, n, way) = fits(t, "* times|multiplied-by #").first().map(|c| (c[0], c[1], true)).or_else(|| fits(t, "* divided-by #").first().map(|c| (c[0], c[1], false)))?;
        let n = n.parse::<f64>().ok().filter(|n| *n != 0.0)?;
        Some((if way { format!("{n} times ") } else { format!("1/{n} of ") }, if way { n } else { 1.0 / n }, the(q)))
    };
    let (said, by, q) = part(t).map(|(a, b, c)| (a.to_string(), b, c)).or_else(behind)?;
    let q = the(q);
    if q.is_empty() || q.starts_with(|c: char| c.is_ascii_digit()) { return None }
    let s = known(q, ask).filter(|s| s.query.is_some())?;
    let line = amount(s.at.map(|v| v * by), &s)?;
    Some(page(text, "Result", format!("{said}the {}", s.read), line, vec![s], "Worked out from the figure below", vec![]))
}
/// "population of france plus population of spain", "population of france and germany together"
fn added(text: &str, t: &str, ask: &mut Ask) -> Option<Page> {
    let t = the(t);
    let measure = |q: &str| q.split_once(" of ").map(|(m, _)| m.trim_start_matches("the ").to_string());
    let (a, b, sign) = if let Some(c) = fits(t, "* plus (the) *").into_iter().next() { (c[0].to_string(), c[1].to_string(), 1.0) }
        else if let Some(c) = fits(t, "* minus (the) *").into_iter().next() { (c[0].to_string(), c[1].to_string(), -1.0) }
        else if let Some(c) = fits(t, "(the) difference between (the) * and (the) *").into_iter().find(|c| c[0].contains(" of ")) { (c[0].to_string(), c[1].to_string(), -1.0) }
        else if let Some((m, c)) = [("height", "taller|higher"), ("length", "longer"), ("area", "larger|bigger"), ("depth", "deeper"), ("mass", "heavier")].iter().find_map(|(m, w)| Some((m, fits(t, &format!("how much {w} is|are (the) * than (the) *")).into_iter().next()?))) { (format!("{m} of {}", c[0]), format!("{m} of {}", c[1]), -1.0) }
        else {
            let c = fits(t, "* and * together|combined|in-total|altogether").into_iter().chain(fits(t, "(the) combined|total|joint * and *")).next()?;
            (c[0].to_string(), c[1].to_string(), 1.0)
        };
    let a = a.trim_start_matches("combined ").trim_start_matches("total ").to_string();
    // "that of spain", and "france and spain" with the measure in front of both
    let m = measure(&a);
    let b = match (b.strip_prefix("that of "), &m) { (Some(r), Some(m)) => format!("{m} of {r}"), (Some(_), None) => return None, _ => b };
    let b = if known(&b, &mut |q| ask(q)).is_none() || measure(&b).is_none() { match &m { Some(m) if !b.contains(" of ") => format!("{m} of {b}"), _ => match a.rsplit_once(" in ") { Some((f, _)) if !b.contains(" in ") => format!("{f} in {b}"), _ => b } } } else { b };
    let (x, y) = (known(&a, ask)?, known(&b, ask)?);
    if x.dim != y.dim || (x.measure == "population") != (y.measure == "population") || x.query.is_none() && y.query.is_none() { return None }
    // A temperature beside another has no sum
    if x.dim == unit::made("K") { return None }
    let line = amount(if sign > 0.0 { [x.at[0] + y.at[0], x.at[1] + y.at[1]] } else { [x.at[0] - y.at[1], x.at[1] - y.at[0]] }, &x)?;
    let read = format!("{} {} {}", x.read, if sign > 0.0 { "+" } else { "−" }, y.read);
    Some(page(text, if sign > 0.0 { "Sum" } else { "Difference" }, read, line, vec![x, y], "The figures are sourced; the rest was worked out from them", vec![]))
}
/// "is the population of india larger than that of china"
fn larger(text: &str, t: &str, ask: &mut Ask) -> Option<Page> {
    let (more, less) = ("larger|bigger|greater|higher|longer|more|taller|deeper", "smaller|less|lower|shorter|shallower");
    let c = fits(t, &format!("(so) is|was (the) * of * {more}|{less} than (that|the) (of) *")).into_iter().next()?;
    let m = c[0];
    let b = c[2].strip_prefix(&format!("{m} of ")).unwrap_or(c[2]);
    let up = more.split('|').any(|w| t.to_lowercase().contains(&format!(" {w} than ")));
    let (x, y) = (known(&format!("{m} of {}", c[1]), ask)?, known(&format!("{m} of {b}"), ask)?);
    if x.dim != y.dim || x.at[0] < y.at[1] && y.at[0] < x.at[1] { return None }
    let yes = (x.at[0] > y.at[0]) == up && x.at[0] != y.at[0];
    let line = format!("{}: {} against {}", if yes { "Yes" } else { "No" }, x.shown, y.shown);
    let read = format!("is the {m} of {} {} than that of {b}", c[1], if up { "larger" } else { "smaller" });
    Some(page(text, "Comparison", read, line, vec![x, y], "The figures are sourced; which one is larger was worked out from them", vec![]))
}
/// The page, if this is one question inside another.
pub fn read(text: &str, ask: &mut Ask) -> Option<Page> {
    let t = text.trim().trim_end_matches(['?', '.', '!', ' ']);
    if t.len() > 200 || t.contains(['\n', '"']) { return None }
    written(text, t, ask).or_else(|| outmost(text, t, ask)).or_else(|| joined(text, t, ask)).or_else(|| chained(text, t, ask)).or_else(|| larger(text, t, ask)).or_else(|| times(text, t, ask)).or_else(|| added(text, t, ask))
}
