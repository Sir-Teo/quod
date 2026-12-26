//! What people type about measurements: `5.2 ± 0.1 m`, `5.2(1)`, `12 V ± 5 %`, and whole questions with a formula and the
//! measured values of its letters.
use quod_area::{fold, unit};
use quod_expr::Expr;

pub fn num(e: &Expr) -> Option<f64> {
    quod_area::draw::num(e)
}
pub fn s(t: impl Into<String>) -> Expr {
    Expr::str(t)
}
pub fn rule(k: &str, v: Expr) -> Expr {
    Expr::call("Rule", vec![s(k), v])
}
/// All spellings of the sign as `±`. `5 +-3` stays the sum that it is; `5.0+-0.3` and `5 +- 3` are measurements.
pub fn signs(t: &str) -> String {
    let mut t = format!(" {} ", t.trim()).replace('−', "-");
    for w in ["+/-", "+\\-", " plus or minus ", " plus/minus ", " plus minus ", " plusminus ", " give or take "] { t = t.replace(w, " ± ") }
    let mut from = 0;
    while let Some(k) = t[from..].find("+-").map(|k| k + from) {
        let (a, b) = (t[..k].ends_with(' '), t[k + 2..].starts_with(' '));
        let whole = t[..k].trim_end().rsplit(|c: char| !(c.is_ascii_digit() || c == '.')).next().is_some_and(|n| n.contains('.'));
        if a == b && (a || whole) || !a && b { t.replace_range(k..k + 2, "  ± "); from = k + 5 } else { from = k + 2 }
    }
    t.split_whitespace().collect::<Vec<_>>().join(" ")
}
fn plain(t: &str) -> Option<Expr> {
    unit::typed(t.trim()).filter(|e| e.as_rat().is_some())
}
/// A number, or a quantity whose number is one.
fn amount(t: &str) -> Option<(Expr, String)> {
    let t = t.trim();
    if let Some(v) = plain(t) { return Some((v, String::new())) }
    let e = unit::read(t)?;
    let [v, u] = e.args_of("Quantity")? else { return None };
    v.as_rat().map(|_| (v.clone(), u.as_str().unwrap_or("").to_string()))
}
fn made(v: Expr, e: Expr, u: &str) -> Option<Expr> {
    let a = Expr::call("Around", vec![v, e]);
    unit::is_around(&a).then(|| unit::quantity(a, u))
}
/// `5.2 ± 0.1`, `5.2 ± 0.1 m`, `5.2 m ± 2 mm`, `(5.2 ± 0.1) m`, `12 V ± 5%`, `1.2345(67) m`. Nothing without an error.
pub fn measured(t: &str) -> Option<Expr> {
    let t = t.trim();
    if let Some((a, b)) = t.split_once('±') {
        let (a, b) = (a.trim(), b.trim());
        // (5.2 ± 0.1) m
        if let Some(a) = a.strip_prefix('(') {
            let (b, u) = b.split_once(')')?;
            let u = u.trim();
            let ((v, x), (e, y)) = (amount(a)?, amount(b)?);
            return if x.is_empty() && y.is_empty() && (u.is_empty() || unit::unit(u).is_some()) { made(v, e, u) } else { None };
        }
        let (v, x) = amount(a)?;
        // A share of the value itself
        if let Some(p) = b.strip_suffix('%').or(b.strip_suffix("percent")) {
            if x == "%" { return None }
            let e = &(&plain(p)?.as_rat()? / &100.into()) * &v.as_rat()?;
            return made(v, Expr::rat(if e.is_neg() { -&e } else { e }), &x);
        }
        let (e, y) = amount(b)?;
        if x == y || x.is_empty() { return made(v, e, &y) }
        if y.is_empty() { return made(v, e, &x) }
        let (p, q) = (unit::unit(&x)?, unit::unit(&y)?);
        // 20 degC ± 0.5 K is a difference; other scales with a zero of their own are not
        if p.dim != q.dim || !q.zero.is_zero() || p.pi != q.pi || p.root != 1 || q.root != 1 || p.coin != q.coin { return None }
        return made(v, Expr::rat(&(&e.as_rat()? * &q.factor) / &p.factor), &x);
    }
    // 1.2345(67): the error of the last digits
    let (a, r) = t.split_once('(')?;
    let (d, u) = r.split_once(')')?;
    let (digits, u) = (d.trim(), u.trim());
    if digits.is_empty() || digits.len() > 4 || !digits.bytes().all(|b| b.is_ascii_digit()) || !a.trim_start_matches('-').bytes().all(|b| b.is_ascii_digit() || b == b'.') || !a.contains('.') { return None }
    let places = a.split_once('.').map_or(0, |p| p.1.len());
    let e = Expr::rat(&plain(digits)?.as_rat()? / &quod_num::Rat::from(10).pow(places as i64));
    // 6.674(15)e-11
    let (ten, u) = match u.strip_prefix(['e', 'E']).map(|r| r.split_once(' ').unwrap_or((r, ""))) { Some((p, u)) if p.parse::<i32>().is_ok_and(|p| p.abs() < 300) => (p.parse::<i64>().ok()?, u.trim()), _ => (0, u) };
    if !u.is_empty() && unit::unit(u).is_none() { return None }
    let up = quod_num::Rat::from(10).pow(ten);
    made(Expr::rat(&plain(a)?.as_rat()? * &up), Expr::rat(&e.as_rat()? * &up), u)
}
/// With or without an error.
pub fn value(t: &str) -> Option<Expr> {
    let t = signs(t);
    let t = t.trim_start_matches("the value ").trim_start_matches("a value of ").trim_start_matches("value of ");
    if t.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '-' | '.' | '(')) { measured(t).or_else(|| amount(t).map(|(v, u)| unit::quantity(v, &u))) } else { None }
}
pub fn uncertain(t: &str) -> Option<Expr> {
    value(t).filter(is_uncertain)
}
pub fn inner(e: &Expr) -> &Expr {
    match e.args_of("Quantity") { Some([v, _]) => v, _ => e }
}
pub fn unit_of(e: &Expr) -> &str {
    match e.args_of("Quantity") { Some([_, u]) => u.as_str().unwrap_or(""), _ => "" }
}
pub fn is_uncertain(e: &Expr) -> bool {
    unit::is_around(inner(e))
}
pub fn is_value(e: &Expr) -> bool {
    is_uncertain(e) || num(inner(e)).is_some()
}
pub fn said_value(e: &Expr) -> String {
    let (v, u) = (inner(e), unit_of(e));
    let t = if unit::is_around(v) { typed(v) } else { num(v).map_or(v.to_string(), |x| x.to_string()) };
    if u.is_empty() { t } else { format!("{t} {u}") }
}
/// As it was typed, where the figures are short enough to be that; the rounded ones otherwise.
fn typed(v: &Expr) -> String {
    let t = |e: &Expr| num(e).map_or(e.to_string(), |x| x.to_string());
    let (a, b) = (t(&v.args()[0]), t(&v.args()[1]));
    if a.len() + b.len() < 18 { format!("{a} ± {b}") } else { unit::math::around_text(v) }
}
/// At one of these words outside of brackets.
pub fn split<'t>(t: &'t str, by: &[&str]) -> Vec<&'t str> {
    let (mut v, mut from, mut depth) = (vec![], 0, 0);
    for (k, c) in t.char_indices() {
        match c { '(' | '[' | '{' => depth += 1, ')' | ']' | '}' => depth -= 1, _ => {} }
        if depth == 0 && k >= from { if let Some(w) = by.iter().find(|w| t[k..].starts_with(**w)) { v.push(&t[from..k]); from = k + w.len(); } }
    }
    v.push(&t[from..]);
    v.into_iter().map(str::trim).filter(|p| !p.is_empty()).collect()
}
fn bare(t: &str) -> &str {
    let t = t.trim();
    match t.as_bytes() { [b'{', .., b'}'] | [b'[', .., b']'] => t[1..t.len() - 1].trim(), _ => t }
}
/// Several measured values: `5.2 ± 0.1, 5.0 ± 0.2 and 5.4 ± 0.1`.
pub fn several(t: &str) -> Option<Expr> {
    let t = signs(bare(t));
    let v: Vec<Expr> = split(&t, &[", and ", ", ", ";", ",", " and "]).into_iter().map(measured).collect::<Option<_>>()?;
    alike(v)
}
/// A unit that only the last one has is meant for all.
fn alike(mut v: Vec<Expr>) -> Option<Expr> {
    if v.len() < 2 { return None }
    let u = unit_of(v.last()?).to_string();
    if !u.is_empty() && v[..v.len() - 1].iter().all(|x| unit_of(x).is_empty()) { v.iter_mut().rev().skip(1).for_each(|x| *x = unit::quantity(x.clone(), &u)) }
    Some(Expr::list(v))
}
pub fn is_several(e: &Expr) -> bool {
    e.is_list() && e.len() > 1 && !e.args().is_empty() && e.args().iter().all(is_uncertain)
}
/// The same thing measured several times: `9.8, 10.1, 9.9 m`.
pub fn readings(t: &str) -> Option<Expr> {
    let t = bare(t);
    let parts: Vec<&str> = if t.contains([',', ';']) { split(t, &[", and ", ", ", ";", ",", " and "]) } else { t.split_whitespace().filter(|w| *w != "and").collect() };
    let mut u = String::new();
    // Without commas the unit is a word of its own
    let parts = match parts.split_last() { Some((l, r)) if !t.contains([',', ';']) && plain(l).is_none() && unit::unit(l).is_some() => { u = l.to_string(); r } _ => &parts[..] };
    let v: Vec<(Expr, String)> = parts.iter().map(|p| amount(p)).collect::<Option<_>>()?;
    if let Some(x) = v.last().filter(|x| !x.1.is_empty()) { u = x.1.clone() }
    if v.len() < 2 || v.iter().any(|x| !x.1.is_empty() && x.1 != u) { return None }
    Some(Expr::list(v.into_iter().map(|x| unit::quantity(x.0, &u)).collect()))
}
pub fn is_readings(e: &Expr) -> bool {
    e.is_list() && e.len() > 1 && (0..e.len()).all(|k| e.at(k).is_some_and(|x| num(inner(&x)).is_some() && (e.args().is_empty() || unit_of(&x) == unit_of(&e.args()[0]))))
}
pub fn said_list(e: &Expr) -> String {
    let v: Vec<String> = (0..e.len()).filter_map(|k| e.at(k)).map(|x| said_value(&x)).collect();
    if v.len() > 10 { format!("{}, ... ({} values)", v[..6].join(", "), v.len()) } else { v.join(", ") }
}
/// 95%, 95 percent, 0.95, k = 2
pub fn confidence(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let t = t.trim_end_matches(" confidence").trim_end_matches(" level").trim_end_matches(" confidence").trim();
    let p = ["%", " percent", " per cent"].iter().find_map(|w| t.strip_suffix(w));
    let r = match p { Some(p) => &plain(p)?.as_rat()? / &100.into(), None => plain(t)?.as_rat()? };
    Some(Expr::rat(r)).filter(is_confidence)
}
pub fn is_confidence(e: &Expr) -> bool {
    num(e).is_some_and(|x| (0.5..1.0).contains(&x))
}
pub fn said_share(e: &Expr) -> String {
    num(e).map_or(e.to_string(), |x| format!("{}%", quod_area::forms::figure(100.0 * x)))
}
pub fn free(t: &str) -> Option<Expr> {
    let t = fold(t.trim()).replace('=', " ");
    let t = ["degrees of freedom", "degree of freedom", "df"].iter().find_map(|w| t.strip_prefix(w).or(t.strip_suffix(w))).unwrap_or(&t);
    plain(t.trim()).filter(is_free)
}
pub fn is_free(e: &Expr) -> bool {
    e.is_sym("Infinity") || num(e).is_some_and(|x| (1.0..=1e9).contains(&x))
}
/// What is known about the values between two limits.
pub const SHAPES: &[(&str, &[&str])] = &[
    ("rectangle", &["rectangle", "rectangular", "uniform", "flat", "equally likely", "a rectangle", "box"]),
    ("triangle", &["triangle", "triangular", "a triangle"]),
    ("arcsine", &["arcsine", "u-shaped", "u shaped", "u shape", "sine"]),
];
pub fn shape(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let t = t.trim_end_matches(" distribution").trim_end_matches(" limits");
    SHAPES.iter().find(|x| x.1.contains(&t)).map(|x| s(x.0))
}
pub fn is_shape(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| SHAPES.iter().any(|x| x.0 == t))
}

// ---------- a formula and its letters ----------
/// Things whose formula people take for granted: words, formula, and its letters with their names.
type Thing = (&'static [&'static str], &'static str, &'static [(&'static str, &'static [&'static str])]);
const MOVES: &[&str] = &["i", "you", "he", "she", "it", "we", "they", "a", "the", "car", "runner", "sprinter", "train", "bike", "cyclist", "ran", "run", "runs", "walked", "walk", "drove", "drive", "drives", "cycled", "travelled", "traveled", "travels", "moved", "moves", "goes", "went", "swam", "rolled", "rolls", "ball"];
/// What a letter of such a formula is measured in, so that values without a name find their place: 9.8 s is no distance.
const IN: &[(&str, &str)] = &[("m", "kg"), ("V", "m^3"), ("s", "m"), ("t", "s"), ("U", "V"), ("I", "A"), ("L", "m"), ("T", "s"), ("l", "m"), ("w", "m"), ("h", "m"), ("a", "m"), ("r", "m"), ("b", "m")];
fn suits(letter: &str, v: &Expr) -> bool {
    let u = unit_of(v);
    u.is_empty() || IN.iter().find(|x| x.0 == letter).and_then(|x| Some(unit::unit(x.1)?.dim == unit::unit(u)?.dim)).unwrap_or(false)
}
const THINGS: &[Thing] = &[
    (&["area of a rectangle", "area of the rectangle", "rectangle area", "area of a rectangular"], "l*w", &[("l", &["length", "sides", "side"]), ("w", &["width", "side"])]),
    (&["area of a square", "square area"], "a^2", &[("a", &["side", "side length", "edge", "length"])]),
    (&["area of a circle", "circle area", "area of the circle"], "pi*r^2", &[("r", &["radius"])]),
    (&["area of a triangle", "triangle area"], "b*h/2", &[("b", &["base"]), ("h", &["height"])]),
    (&["volume of a sphere", "volume of a ball", "sphere volume"], "4/3*pi*r^3", &[("r", &["radius"])]),
    (&["volume of a cube", "cube volume"], "a^3", &[("a", &["side", "edge", "side length", "length"])]),
    (&["volume of a cylinder", "cylinder volume"], "pi*r^2*h", &[("r", &["radius"]), ("h", &["height", "length"])]),
    (&["volume of a box", "volume of a block"], "l*w*h", &[("l", &["length"]), ("w", &["width"]), ("h", &["height"])]),
    (&["density"], "m/V", &[("m", &["mass"]), ("V", &["volume"])]),
    (&["speed", "average speed", "velocity"], "s/t", &[("s", &["distance", "way", "length"]), ("t", &["time"])]),
    (&["resistance"], "U/I", &[("U", &["voltage"]), ("I", &["current"])]),
    (&["electric power", "electrical power", "power"], "U*I", &[("U", &["voltage"]), ("I", &["current"])]),
    (&["g from a pendulum", "acceleration of gravity from a pendulum", "gravity from a pendulum"], "4*pi^2*L/T^2", &[("L", &["length"]), ("T", &["period", "time"])]),
];
/// The letters of the formula: Greek ones and names of several letters are one each.
fn name(t: &str) -> bool {
    let mut c = t.chars();
    c.next().is_some_and(char::is_alphabetic) && t.chars().count() < 16 && c.all(|c| c.is_alphanumeric() || c == '_' || c == '\'')
}
const FUNCTIONS: &[&str] = &["pi", "π", "sqrt", "sin", "cos", "tan", "ln", "log", "log10", "exp", "arctan", "atan", "arcsin", "asin", "arccos", "acos", "sinh", "cosh", "tanh", "abs", "e"];
/// Letters of one sign, which everyday notation keeps apart: `qq0` would be q times q0.
const PLAIN: &[&str] = &["a", "b", "c", "f", "g", "h", "k", "m", "n", "p", "u", "v"];
/// The formula with a safe name for each letter: `I` is a current here and no root of -1. The error is the name without a value.
pub fn parsed(formula: &str, letters: &[String]) -> Result<Expr, String> {
    let c: Vec<char> = formula.chars().collect();
    let (mut out, mut k) = (String::new(), 0);
    let safe = |n: &str| letters.iter().position(|l| l == n).and_then(|j| PLAIN.get(j)).map(|n| n.to_string());
    while k < c.len() {
        if !c[k].is_alphabetic() { out.push(c[k]); k += 1; continue }
        let from = k;
        while k < c.len() && (c[k].is_alphanumeric() || c[k] == '_' || c[k] == '\'') { k += 1 }
        let w: String = c[from..k].iter().collect();
        let next = c[k..].iter().find(|c| !c.is_whitespace());
        let low = w.to_lowercase();
        if let Some(q) = safe(&w) {
            out += &format!(" {q}{}", if next == Some(&'(') { "*" } else { " " });
        } else if FUNCTIONS.contains(&&low[..]) {
            out += if low == "e" { "E" } else if low == "log10" { "(1/ln(10)) ln " } else if low == "π" { "pi" } else { &low };
            if low == "pi" || low == "π" { out.push(if next == Some(&'(') { '*' } else { ' ' }) }
        } else {
            // rh is r times h; pir2 is not guessed at
            let one: Option<Vec<String>> = w.chars().map(|c| safe(&c.to_string())).collect();
            match one { Some(v) => out += &format!(" {} ", v.join("*")), None => return Err(w) }
        }
    }
    let e = quod_expr::parse_math(out.trim()).map_err(|_| formula.to_string())?;
    Ok(e.rebuild_with(&|t| PLAIN.iter().position(|p| t.is_sym(p)).map(|j| Expr::sym(&format!("qq{j}"))), &mut |t| t))
}
const ASKING: &[&str] = &[
    "what do i get for", "how much is", "what is", "what's", "whats", "what are", "calculate", "find", "compute", "work out", "determine", "give me", "give", "show", "please", "estimate", "the", "an", "a", "propagate", "propagation of", "error propagation", "uncertainty propagation", "propagate error", "propagate the error",
    "propagated error", "propagated uncertainty", "combined standard uncertainty", "combined uncertainty", "standard uncertainty", "uncertainty budget", "error budget", "budget", "uncertainties", "uncertainty", "errors", "error", "error bars", "error bar", "absolute", "relative", "total", "value and", "and its", "of", "in", "on", "for", "through", "from", "to", "resulting", "result", "how big is", "how large is", "how uncertain is", "how accurate is", "how precise is", "what does", "look like", ":", ",", "?", "value",
];
/// Without the words of the question in front.
fn body(t: &str) -> &str {
    let mut t = t.trim();
    'again: loop {
        for w in ASKING {
            if let Some(r) = t.get(..w.len()).filter(|h| h.eq_ignore_ascii_case(w)).map(|_| &t[w.len()..]) {
                if (!w.starts_with(char::is_alphabetic) || r.is_empty() || r.starts_with([' ', ':', ','])) && !r.trim_start().starts_with(['=', '*', '/', '^']) { t = r.trim_start(); if t.is_empty() { return t } continue 'again }
            }
        }
        return t.trim_end_matches(['?', '.', ':', ',']).trim();
    }
}
fn call(formula: &str, letters: Vec<(String, Expr)>) -> Expr {
    Expr::call("UncertaintyBudget", vec![s(formula), Expr::list(letters.into_iter().map(|(n, v)| rule(&n, v)).collect())])
}
/// The measured numbers inside of a formula as letters of their own: `sqrt(4.0 ± 0.1)` is `sqrt(a)`.
fn inline(t: &str) -> Option<Expr> {
    let mut t = t.replace(" times ", " * ").replace(" multiplied by ", " * ").replace(" divided by ", " / ").replace(" plus ", " + ").replace(" minus ", " - ").replace(" squared", "^2").replace(" cubed", "^3").replace("square root of ", "sqrt ").replace(['×', '·'], "*").replace('÷', "/");
    for f in FUNCTIONS { t = t.replace(&format!("{f} of "), &format!("{f} ")) }
    let mut v: Vec<(String, Expr)> = vec![];
    // 1.2345(67) is a value with its error, and no product
    let mut at = 0;
    while let Some(k) = t[at..].find('(').map(|k| k + at) {
        at = k + 1;
        let from = t[..k].rfind(|c: char| !(c.is_ascii_digit() || c == '.')).map_or(0, |p| p + t[p..].chars().next().map_or(1, char::len_utf8));
        let Some(close) = t[k..].find(')').map(|c| k + c + 1).filter(|_| t[from..k].contains('.')) else { continue };
        let ten = if t[close..].starts_with(['e', 'E']) { t[close..].find(' ').map_or(t.len(), |x| x + close) } else { close };
        let to = ten + reach(&t[ten..]);
        let Some((e, to)) = [to, ten].into_iter().find_map(|to| Some((measured(t[from..to].trim())?, to))) else { continue };
        put(&mut t, &mut v, from, to, e)?;
        // Brackets may have gone, and what stood behind them has moved
        at = 0;
    }
    while let Some(k) = t.find('±') {
        let digit = |c: char| c.is_ascii_digit() || c == '.';
        // Backwards over a unit and the number
        let left = t[..k].trim_end();
        let start = left.rfind(['(', '+', '*', '/', ',', '=']).map_or(0, |p| p + 1);
        // The 10 of log10 is no value
        let from = left[start..].char_indices().find(|(p, c)| digit(*c) && !left[..start + p].ends_with(char::is_alphanumeric)).map(|x| x.0 + start)?;
        // 3 - 2 ± 1, but -2 ± 1 at the beginning
        let from = left[from..].rfind(" - ").and_then(|p| Some(from + p + 3 + left[from + p + 3..].find(digit)?)).unwrap_or(from);
        let from = if t[..from].trim_end().ends_with('-') && (t[..from].trim_end().trim_end_matches('-').trim_end().is_empty() || t[..from].trim_end().trim_end_matches('-').trim_end().ends_with(['(', '*', '/', '+'])) { t[..from].trim_end().len() - 1 } else { from };
        // Forwards over the error and its unit, up to a sign that stands apart, or to the end of a bracket
        let right = &t[k + '±'.len_utf8()..];
        let skip = right.len() - right.trim_start().len();
        let number = right[skip..].find(|c| !digit(c)).unwrap_or(right.len() - skip) + skip;
        let rest = &right[number..];
        let stop = reach(rest);
        let has_unit = rest[..stop].trim();
        let to = k + '±'.len_utf8() + number + if has_unit == "%" || quod_area::unit::unit(has_unit).is_some() { stop } else { return None };
        // (3.0 ± 0.1 m)^2, and (5.2 ± 0.1) m
        let (mut a, mut b) = (from, to);
        if t[..a].trim_end().ends_with('(') && t[b..].trim_start().starts_with(')') {
            let close = b + t[b..].find(')')? + 1;
            let open = t[..a].trim_end().len() - 1;
            let after = &t[close..];
            let stop = after.char_indices().find(|(j, c)| matches!(c, ')' | '(' | '+' | '^') || matches!(c, '*' | '/' | '-') && after[..*j].ends_with(' ')).map_or(after.len(), |x| x.0);
            let u = after[..stop].trim();
            let call = t[..open].ends_with(char::is_alphabetic);
            if has_unit.is_empty() && !u.is_empty() && !call {
                quod_area::unit::unit(u)?;
                let e = measured(&format!("{} {u}", &t[open..close]))?;
                put(&mut t, &mut v, open, close + stop, e)?;
                continue;
            }
        }
        while t[a..b].starts_with(' ') { a += 1 }
        while t[a..b].ends_with(' ') { b -= 1 }
        let e = measured(&t[a..b])?;
        put(&mut t, &mut v, a, b, e)?;
    }
    // Exact ones with a unit are letters too: 10.0 ± 0.1 m / 2 s
    let mut at = 0;
    while let Some(k) = t[at..].find(|c: char| c.is_ascii_digit()).map(|k| k + at) {
        let end = k + t[k..].find(|c: char| !(c.is_ascii_digit() || c == '.')).unwrap_or(t.len() - k);
        at = end;
        let u = t[end..end + reach(&t[end..])].trim_end();
        if t[..k].ends_with(|c: char| c.is_alphanumeric() || matches!(c, '^' | '_')) || v.iter().any(|x| x.0 == u.trim()) || u.trim().is_empty() || FUNCTIONS.contains(&u.trim()) || unit::unit(u.trim()).is_none() { continue }
        let (e, b) = (unit::quantity(plain(&t[k..end])?, u.trim()), end + u.len());
        put(&mut t, &mut v, k, b, e)?;
        at = 0;
    }
    if v.len() > 12 || !v.iter().any(|x| is_uncertain(&x.1)) { return None }
    // What was read as a letter is put back where the formula is shown
    parsed(&t, &v.iter().map(|x| x.0.clone()).collect::<Vec<_>>()).ok()?;
    Some(call(t.split_whitespace().collect::<Vec<_>>().join(" ").as_str(), v))
}
/// How far a unit goes: to a bracket, or to a sign that stands apart.
fn reach(rest: &str) -> usize {
    rest.char_indices().find(|(j, c)| matches!(c, ')' | '(' | '+' | '±' | ',') || matches!(c, '*' | '/' | '-') && rest[..*j].ends_with(' ')).map_or(rest.len(), |x| x.0)
}
fn put(t: &mut String, v: &mut Vec<(String, Expr)>, a: usize, b: usize, e: Expr) -> Option<()> {
    let n = ["a", "b", "c", "d", "f", "g", "h", "j", "k", "m", "n", "p"].get(v.len())?.to_string();
    // (5.0 ± 0.1) + 2 is a + 2, but sqrt(4.0 ± 0.1) keeps its brackets
    let (l, r) = (t[..a].trim_end(), t[b..].trim_start());
    let (a, b) = match (l.strip_suffix('('), r.strip_prefix(')')) { (Some(x), Some(y)) if !x.ends_with(char::is_alphabetic) => (x.len(), t.len() - y.len()), _ => (a, b) };
    t.replace_range(a..b, &n);
    v.push((n, e));
    Some(())
}
/// `r = 2.0 ± 0.1 cm`, `r is 2.0 ± 0.1 cm`
fn assigned(p: &str) -> Option<(String, Expr)> {
    let (n, r) = p.split_once('=').or_else(|| p.split_once(" is "))?;
    let n = n.trim();
    name(n).then(|| Some((n.to_string(), value(r)?)))?
}
/// A whole question with a formula: `V = pi r^2 h with r = 2.0 ± 0.1 cm and h = 5.0 ± 0.2 cm`, `(3.0 ± 0.1)^2`.
pub fn case(t: &str) -> Option<Expr> {
    if t.len() > 600 || !t.contains(['±', '+', '(']) && !t.contains("plus") && !t.contains("give or take") { return None }
    let t = signs(t);
    if !t.contains('±') && !t.contains(')') { return None }
    let t = t.trim().trim_end_matches(['?', '.']);
    let t = ["with its uncertainty", "with uncertainty", "with its error", "with error", "and its uncertainty", "and its error"].iter().find_map(|w| t.strip_suffix(w)).unwrap_or(t).trim_end_matches([' ', ',']);
    if let Some(e) = spoken(t) { return Some(e) }
    let mut left = vec![];
    let mut letters: Vec<(String, Expr)> = vec![];
    for p in split(t, &[", and ", ", ", "; ", " and ", " with ", " where ", " when ", " given ", " if ", " for "]) {
        let p = ["if ", "with ", "where ", "when ", "given ", "for ", "and ", "let "].iter().find_map(|w| p.strip_prefix(w)).unwrap_or(p);
        match assigned(p) { Some(x) if !letters.iter().any(|l| l.0 == x.0) => letters.push(x), _ => left.push(p) }
    }
    let text = body(left.first().copied().unwrap_or(""));
    if letters.iter().any(|l| is_uncertain(&l.1)) && letters.len() <= 12 {
        let [_] = left[..] else { return None };
        // density if m = 25.3 ± 0.1 g and V = 3.2 ± 0.2 cm^3
        if let Some(th) = THINGS.iter().find(|th| th.0.contains(&&text.to_lowercase()[..])) { return (th.2.len() == letters.len() && th.2.iter().all(|f| letters.iter().any(|l| l.0 == f.0))).then(|| call(th.1, letters)) }
        // R = U/I is said as its right side
        let f = text.split_once('=').filter(|(l, _)| l.split_whitespace().all(|w| name(w)) && l.split_whitespace().count() < 4).map_or(text, |p| p.1.trim());
        if f.is_empty() || f.contains('=') { return None }
        let names: Vec<String> = letters.iter().map(|l| l.0.clone()).collect();
        // "kinetic energy 1/2 m v^2": the name in front of the formula says nothing more
        let f = { let mut g = f; for _ in 0..4 { if parsed(g, &names).is_ok() { break } match g.split_once(' ') { Some((w, r)) if w.len() > 2 && w.chars().all(char::is_alphabetic) && !names.iter().any(|n| n == w) => g = r.trim(), _ => break } } if parsed(g, &names).is_ok() { g } else { f } };
        // A letter without a value is named when it is worked out; anything else that is no formula is not for this reader
        return match parsed(f, &names) { Ok(_) => Some(call(f, letters)), Err(w) if name(&w) && w.chars().count() < 3 && f.contains(['*', '/', '+', '-', '^']) => Some(call(f, letters)), Err(_) => None };
    }
    // "relative uncertainty of 5.0 ± 0.2" asks for a percentage, and has its own wording
    let low = t.to_lowercase();
    let share = ["relative ", "percent", "fractional "].iter().any(|w| low.contains(w));
    thing(t).or_else(|| if left.len() == 1 { inline(body(t)).filter(|e| !share || e.args()[0].as_str() != Some("a")) } else { None })
}
/// `divide 100 ± 2 by 5.0 ± 0.1`, `the sum of 3.2 ± 0.1 and 4.5 ± 0.2`
fn spoken(t: &str) -> Option<Expr> {
    const HOW: &[(&str, &[&str], &str)] = &[
        ("divide ", &[" by "], "a / b"), ("quotient of ", &[" and "], "a / b"), ("ratio of ", &[" and ", " to "], "a / b"), ("multiply ", &[" by ", " with ", " and "], "a * b"), ("product of ", &[" and "], "a * b"),
        ("add ", &[" and ", " to ", " plus "], "a + b"), ("sum of ", &[" and "], "a + b"), ("subtract ", &[" from "], "b - a"), ("difference of ", &[" and "], "a - b"), ("difference between ", &[" and "], "a - b"),
    ];
    let t = body(t);
    const ONE: &[(&str, &str, &str)] = &[("half of ", "", "a / 2"), ("square of ", "", "a^2"), ("cube of ", "", "a^3"), ("reciprocal of ", "", "1 / a"), ("twice ", "", "2 a"), ("", " squared", "a^2"), ("", " cubed", "a^3")];
    if let Some(e) = ONE.iter().find_map(|(before, after, f)| value(t.strip_prefix(before)?.strip_suffix(after)?).filter(is_uncertain).map(|a| call(f, vec![("a".into(), a)]))) { return Some(e) }
    HOW.iter().find_map(|(w, by, f)| {
        let r = t.get(..w.len()).filter(|h| h.eq_ignore_ascii_case(w)).map(|_| &t[w.len()..])?;
        by.iter().find_map(|by| {
            let (a, b) = r.split_once(by)?;
            let (a, b) = (value(a)?, value(b)?);
            (is_uncertain(&a) || is_uncertain(&b)).then(|| call(f, vec![("a".into(), a), ("b".into(), b)]))
        })
    })
}
/// `volume of a cylinder with radius 2.0 ± 0.1 cm and height 5.0 ± 0.2 cm`
fn thing(t: &str) -> Option<Expr> {
    let text = body(t);
    let low = text.to_lowercase();
    if low.len() != text.len() { return None }
    let (th, w) = THINGS.iter().find_map(|th| th.0.iter().filter(|w| low.starts_with(**w)).max_by_key(|w| w.len()).map(|w| (th, w)))?;
    let mut free: Vec<_> = th.2.iter().collect();
    let mut v = vec![];
    for p in split(text[w.len()..].trim(), &[", and ", ", ", " and ", " by ", " x ", " times ", " × ", " in "]) {
        let p = ["if", "with", "of", "from", "that is", "where", "when", "sides", "a", "the", "for"].iter().fold(p, |p, w| p.strip_prefix(w).filter(|r| r.starts_with(' ')).map_or(p, str::trim_start));
        let at = p.find(|c: char| c.is_ascii_digit() || c == '(')?;
        let (word, val) = (p[..at].trim().trim_end_matches(['=', ':']).trim(), value(&p[at..])?);
        let word = word.trim_end_matches(" of").trim_end_matches(" is").trim().to_lowercase();
        // "if i ran 100 m" names nothing, and of "a block with mass 54.2 g" the mass is named
        let word = if !word.is_empty() && word.split(' ').all(|w| MOVES.contains(&w)) { String::new() } else { word };
        let word = match word.rsplit_once(' ') { Some((front, last)) if front.split(' ').all(|w| crate::story::FILL.contains(&w)) && th.2.iter().any(|f| f.1.contains(&last)) => last.to_string(), _ => word };
        let k = if word.is_empty() { free.iter().position(|f| suits(f.0, &val))? } else { free.iter().position(|f| f.1.contains(&&word[..]) || f.0 == word)? };
        if k >= free.len() { return None }
        if !suits(free[k].0, &val) { return None }
        v.push((free.remove(k).0.to_string(), val));
    }
    (free.is_empty() && v.iter().any(|x| is_uncertain(&x.1))).then(|| {
        // The order of the formula
        v.sort_by_key(|x| th.2.iter().position(|f| f.0 == x.0));
        // 3.0 ± 0.1 by 4.0 ± 0.1 m
        if let Some(u) = v.last().map(|x| unit_of(&x.1).to_string()).filter(|u| !u.is_empty() && th.1.starts_with("l*")) { for x in &mut v { if unit_of(&x.1).is_empty() { x.1 = unit::quantity(x.1.clone(), &u) } } }
        call(th.1, v)
    })
}
pub fn is_case(e: &Expr) -> bool {
    let e = e.args_of("Findings").and_then(|r| r.first()?.args_of("Hold")?.first()).unwrap_or(e);
    e.args_of("UncertaintyBudget").is_some_and(|a| a.len() > 1 && a[0].as_str().is_some() && is_letters(&a[1]))
}
pub fn said_case(e: &Expr) -> String {
    let e = e.args_of("Findings").and_then(|r| r.first()?.args_of("Hold")?.first()).unwrap_or(e);
    let Some([f, l, ..]) = e.args_of("UncertaintyBudget") else { return e.to_string() };
    format!("{} with {}", f.as_str().unwrap_or(""), said_letters(l))
}
pub fn is_letters(e: &Expr) -> bool {
    e.is_list() && !e.args().is_empty() && e.args().iter().all(|r| matches!(r.args_of("Rule"), Some([n, v]) if n.as_str().is_some_and(name) && is_value(v)))
}
pub fn said_letters(e: &Expr) -> String {
    e.args().iter().filter_map(|r| r.args_of("Rule")).map(|r| format!("{} = {}", r[0].as_str().unwrap_or(""), said_value(&r[1]))).collect::<Vec<_>>().join(", ")
}

/// Uncertainties with their degrees of freedom: `0.1 with 4 and 0.2 with 10 degrees of freedom`, `{{0.1, 4}, {0.2, 10}}`
pub fn freedoms(t: &str) -> Option<Expr> {
    if t.trim().starts_with('{') { return quod_expr::parse(t).ok().filter(is_freedoms) }
    let t = fold(t.trim()).replace(" degrees of freedom", "").replace(" df", "");
    let v = split(&t, &[", and ", ", ", "; ", " and "]).into_iter().map(|p| {
        let p = p.split_once('=').map_or(p, |x| x.1.trim());
        let (u, n) = [" with ", " on ", " at "].iter().find_map(|w| p.split_once(w))?;
        Some(Expr::list(vec![plain(u)?, free(n)?]))
    }).collect::<Option<Vec<_>>>()?;
    Some(Expr::list(v)).filter(is_freedoms)
}
pub fn is_freedoms(e: &Expr) -> bool { e.is_list() && !e.args().is_empty() && e.args().iter().all(|p| p.is_list() && p.args().len() == 2) }
pub fn said_freedoms(e: &Expr) -> String { e.args().iter().map(|p| format!("{} with {} degrees of freedom", said_value(&p.args()[0]), p.args()[1])).collect::<Vec<_>>().join(", ") }
