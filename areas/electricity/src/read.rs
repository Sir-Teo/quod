//! What people type about circuits: 4k7, 100n, 20 ma, 100 and 220 ohm, 10k + (4.7k || 2.2k).
use quod_area::unit::{self, exact, quantity};
use quod_area::{Cx, No, R};
use quod_expr::Expr;
use quod_num::Rat;

pub fn list(v: Vec<Expr>) -> Expr {
    Expr::list(v)
}
pub fn rule(name: &str, v: Expr) -> Expr {
    Expr::call("Rule", vec![Expr::str(name), v])
}
/// Is this a quantity of the same kind as `like`?
pub fn is(e: &Expr, like: &str) -> bool {
    unit::is(e) && unit::of(e).map(|u| u.dim) == unit::unit(like).map(|u| u.dim)
}
/// The number of a quantity in another unit.
pub fn number(cx: &Cx, e: &Expr, to: &str) -> R<Rat> {
    let of = || {
        let (v, u, t) = (&e.args_of("Quantity")?[0], unit::of(e)?, unit::unit(to)?);
        let v = v.as_rat().or_else(|| v.as_real().and_then(Rat::from_f64))?;
        (u.dim == t.dim && u.pi == t.pi).then(|| &(&v * &u.factor) * &t.factor.recip())
    };
    match of() { Some(r) => Ok(r), None => cx.refuse(No::Input, "This needs a number written out, with its unit") }
}
/// The same, for what cannot be 0 or less.
pub fn above(cx: &Cx, e: &Expr, to: &str) -> R<Rat> {
    let r = number(cx, e, to)?;
    if r > Rat::zero() { Ok(r) } else { cx.refuse(No::Input, "This value has to be above 0") }
}
/// In the unit in which the number is between 1 and 1000: 0.0000001 F is 100 nF.
pub fn neat(r: Rat, of: &str) -> Expr {
    const STEPS: &[(&str, i32)] = &[("G", 9), ("M", 6), ("k", 3), ("", 0), ("m", -3), ("µ", -6), ("n", -9), ("p", -12)];
    let x = r.to_f64().abs();
    let step = STEPS.iter().find(|s| x >= 10f64.powi(s.1) * (1.0 - 1e-12)).unwrap_or(if x == 0.0 { &STEPS[3] } else { &STEPS[7] });
    quantity(Expr::rat(&r * &Rat::from(10).pow(-step.1 as i64)), &format!("{}{of}", step.0))
}

// ---------- one part ----------

/// `100 ohm`, `10k`, `4k7`, `4R7`, `1 meg`, `100n`, `20 ma`: the letter of a prefix may stand alone or take the place of the point.
/// `words` are the unit in small letters. A number without any unit is only an amount of ohms.
fn part(t: &str, unit: &str, words: &[&str]) -> Option<Expr> {
    let t = t.trim().replace('\u{2126}', "Ω").replace('μ', "µ").replace("kilohm", "kohm").replace("kiloohm", "kohm");
    if let Some(e) = unit::read_as(&t, unit).filter(|e| is(e, unit)) {
        return Some(e);
    }
    let low = t.to_lowercase();
    let cut = words.iter().filter(|w| low.ends_with(**w)).map(|w| w.len()).max();
    let rest = t.get(..t.len().checked_sub(cut.unwrap_or(0))?)?.trim();
    let ohms = unit == "ohm";
    let k = rest.find(char::is_alphabetic).unwrap_or(rest.len());
    let (n, more) = (rest[..k].trim(), &rest[k..]);
    let name: String = more.chars().take_while(|c| c.is_alphabetic()).collect();
    let tail = more[name.len()..].trim();
    // A k or an m alone speaks of ohms or of metres; n, p and u alone only of capacitors
    if cut.is_none() && !ohms && !matches!(name.as_str(), "n" | "p" | "u" | "µ") {
        return None;
    }
    let p = match name.as_str() {
        "" if ohms || cut.is_some() => "",
        "R" | "r" if ohms && cut.is_none() => "",
        "k" | "K" => "k",
        "M" | "meg" | "Meg" | "mega" => "M",
        // m ohm is a thousandth for one and a million for another
        "m" if !ohms => "m",
        "u" | "U" | "µ" if !ohms => "µ",
        "n" | "N" if !ohms => "n",
        "p" | "P" if !ohms => "p",
        _ => return None,
    };
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let n = if tail.is_empty() { n.to_string() } else if digits(n) && digits(tail) && !name.is_empty() && !more.contains(' ') { format!("{n}.{tail}") } else { return None };
    n.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '.' | '-')).then(|| exact(&n)).flatten().filter(|v| v.is_number()).map(|v| quantity(v, &format!("{p}{unit}")))
}
pub fn ohms(t: &str) -> Option<Expr> {
    part(t, "ohm", &["ohms", "ohm", "Ω", "ω"])
}
pub fn farads(t: &str) -> Option<Expr> {
    part(t, "F", &["f"])
}
pub fn henries(t: &str) -> Option<Expr> {
    part(t, "H", &["h"])
}
pub fn amps(t: &str) -> Option<Expr> {
    part(t, "A", &["a", "amp", "amps"]).filter(|_| t.to_lowercase().trim().ends_with(['a', 's', 'p', 'e']))
}
pub fn volts(t: &str) -> Option<Expr> {
    part(t, "V", &["v"]).filter(|_| t.to_lowercase().trim().ends_with(['v', 't', 's']))
}
pub fn cell_charge(t: &str) -> Option<Expr> {
    part(t, "Ah", &["ah"]).filter(|_| t.to_lowercase().contains('h')).or_else(|| part(t, "Ah", &["amp hours", "amp hour", "amp-hours"]))
}
pub fn coulombs(t: &str) -> Option<Expr> {
    let t = if matches!(t.trim().to_lowercase().as_str(), "one coulomb" | "a coulomb") { "1 C" } else { t };
    part(t, "C", &["c"]).filter(|_| t.to_lowercase().trim().ends_with(['c', 'b', 's']))
}
pub fn watts(t: &str) -> Option<Expr> {
    part(t, "W", &["w"]).filter(|_| t.to_lowercase().trim().ends_with(['w', 't', 's']))
}
/// `10 kVA`: a watt in another word, for a power of which only a part does work.
pub fn volt_amperes(t: &str) -> Option<Expr> {
    let low = t.trim().to_lowercase();
    part(low.strip_suffix("va").or_else(|| low.strip_suffix("volt-amperes")).map(|n| format!("{n}w"))?.as_str(), "W", &["w"])
}
/// Radio begins at 100 kHz here and ends where light begins: a wavelength of 440 Hz is mostly asked of a sound.
pub fn radio(t: &str) -> Option<Expr> {
    let low = t.trim().to_lowercase();
    let (n, u) = ["khz", "mhz", "ghz", "thz"].iter().zip(["kHz", "MHz", "GHz", "THz"]).find_map(|(l, u)| Some((low.strip_suffix(l)?, u)))?;
    let e = quantity(exact(n.trim()).filter(|n| n.is_number())?, u);
    let f = e.args()[0].as_rat()?.to_f64() * match u { "kHz" => 1e3, "MHz" => 1e6, "GHz" => 1e9, _ => 1e12 };
    (1e5..=3e12).contains(&f).then_some(e)
}
pub fn is_part(e: &Expr) -> bool {
    ["ohm", "F", "H"].iter().any(|u| is(e, u))
}
/// A value of a resistor, a capacitor or a coil.
pub fn component(t: &str) -> Option<Expr> {
    if t.to_lowercase().trim_end().ends_with(['f', 'd', 's']) && !t.contains("ohm") { farads(t) } else { ohms(t).or_else(|| henries(t)) }
}

// ---------- several parts ----------

const COUNTS: &[&str] = &["two", "three", "four", "five", "six", "seven", "eight", "nine", "ten"];
fn count(w: &str) -> Option<usize> {
    COUNTS.iter().position(|c| *c == w).map(|k| k + 2).or_else(|| w.parse().ok()).filter(|n| (2..=100).contains(n))
}
/// `100, 220 and 330 ohm`, `10k 4.7k`, `three 100 ohm resistors`, `2 x 10 uF`, `5 resistors of 100 ohm`
fn several(t: &str, one: fn(&str) -> Option<Expr>, of: &str) -> Option<Expr> {
    const NAMES: &[&str] = &["resistor", "resistors", "capacitor", "capacitors", "inductor", "inductors", "coil", "coils", "cap", "caps", "speaker", "speakers", "of", "a", "an", "each", "identical", "equal", "values", "value", "with"];
    let t = t.trim().trim_start_matches('{').trim_end_matches('}').to_string();
    // "2 resistors of 10 and 20 ohm": how many there are is no value
    let lead = t.split_whitespace().collect::<Vec<_>>().get(..2).filter(|w| NAMES.contains(&w[1].to_lowercase().as_str())).and_then(|w| count(w[0]));
    let words: Vec<&str> = t.split_whitespace().filter(|w| !NAMES.contains(&w.to_lowercase().as_str())).collect();
    let t = format!(" {} ", words.join(" "));
    // Three of a kind
    let low = t.trim().to_lowercase();
    if let Some((n, _)) = low.split_once(' ').and_then(|(n, r)| Some((count(n.trim_end_matches('x'))?, r))) {
        let rest = t.trim().split_once(' ')?.1.trim();
        let rest = rest.strip_prefix("x ").or(rest.strip_prefix("× ")).unwrap_or(rest);
        // "3 10k 4k7" and "2 and 3 ohm" are no such thing, and "4 ohm" is one resistor
        if let Some(e) = one(rest).filter(|_| rest.starts_with(|c: char| c.is_ascii_digit() || c == '.')) {
            return Some(list(vec![e; n]));
        }
    }
    // 100 ohm 200 ohm: a unit belongs to the number before it
    let mut joined = String::new();
    for w in t.split_whitespace() {
        joined.push_str(if w.starts_with(char::is_alphabetic) && !matches!(w, "and" | "plus") && joined.ends_with(|c: char| c.is_ascii_digit()) { "" } else { " " });
        joined.push_str(w);
    }
    let t = format!("{joined} ").replace(" and ", ",").replace(" plus ", ",").replace(['&', '+', ';'], ",");
    // 10k 4.7k, or 2 3 and 4 ohm: every word a value
    let v = t.split(',').map(str::trim).filter(|p| !p.is_empty());
    let mut v: Vec<&str> = v.flat_map(|p| { let w: Vec<&str> = p.split_whitespace().collect(); if w.iter().all(|w| w.starts_with(|c: char| c.is_ascii_digit())) { w } else { vec![p] } }).collect();
    if let Some(n) = lead {
        if v.len() != n + 1 {
            return None;
        }
        v.remove(0);
    }
    if !(2..=100).contains(&v.len()) {
        return None;
    }
    let last = one(v[v.len() - 1])?;
    let end = last.args()[1].as_str()?.to_string();
    // The unit behind the last one belongs to all: 1, 2 and 3 kohm. In "220 and 10k" the letter belongs to its own number
    let written = v[v.len() - 1].to_lowercase().ends_with(|c: char| matches!(c, 'm' | 's' | 'f' | 'h' | 'd' | 'y' | 'v' | 'ω'));
    let one = |p: &str| match exact(p).filter(|x| x.is_number()) { Some(n) if written => Some(quantity(n, &end)), _ => one(p) };
    let v: Vec<Expr> = v.into_iter().map(one).collect::<Option<_>>()?;
    Some(list(v)).filter(|l| are(l, of))
}
pub fn are(e: &Expr, of: &str) -> bool {
    e.args_of("List").is_some_and(|v| (2..=100).contains(&v.len()) && v.iter().all(|x| is(x, of)))
}
pub fn resistors(t: &str) -> Option<Expr> {
    several(t, ohms, "ohm")
}
pub fn capacitors(t: &str) -> Option<Expr> {
    several(t, farads, "F")
}
pub fn coils(t: &str) -> Option<Expr> {
    several(t, henries, "H")
}
/// `100 ohm, 220 ohm`
pub fn said(e: &Expr) -> String {
    let one = |q: &Expr| q.args_of("Quantity").map_or_else(|| q.to_string(), |a| format!("{} {}", decimal(&a[0]), a[1].as_str().unwrap_or("").replace("ohm", "Ω")));
    if e.is_list() { e.args().iter().map(one).collect::<Vec<_>>().join(", ") } else { one(e) }
}
/// Numbers as they are typed, not as fractions.
fn decimal(e: &Expr) -> String {
    e.as_rat().map_or_else(|| e.to_string(), |r| r.to_f64().to_string())
}

// ---------- a circuit in signs ----------

/// `10k + (4.7k || 2.2k)`: + stands for one after the other, || for side by side. As `{"series", 10 kohm, {"parallel", ...}}`.
pub fn network(t: &str) -> Option<Expr> {
    let t = t.replace("||", "|").replace("//", "|").replace(" in series with ", " + ").replace(" in parallel with ", " | ");
    if !t.contains(['+', '|']) || t.len() > 400 {
        return None;
    }
    let (e, rest) = row(&t, 0)?;
    (rest.trim().is_empty() && e.is_list()).then_some(e)
}
fn row(t: &str, depth: usize) -> Option<(Expr, &str)> {
    joined(t, '+', "series", &|t| joined(t, '|', "parallel", &|t| single(t, depth)))
}
fn joined<'a>(t: &'a str, sign: char, name: &str, inner: &dyn Fn(&'a str) -> Option<(Expr, &'a str)>) -> Option<(Expr, &'a str)> {
    let (first, mut rest) = inner(t)?;
    let mut v = vec![Expr::str(name), first];
    while let Some(r) = rest.trim_start().strip_prefix(sign) {
        let (e, r) = inner(r)?;
        v.push(e);
        rest = r;
    }
    Some((if v.len() == 2 { v.pop()? } else { list(v) }, rest))
}
fn single(t: &str, depth: usize) -> Option<(Expr, &str)> {
    let t = t.trim_start();
    if let Some(r) = t.strip_prefix('(').filter(|_| depth < 20) {
        let (e, r) = row(r, depth + 1)?;
        return Some((e, r.trim_start().strip_prefix(')')?));
    }
    let k = t.find(['+', '|', '(', ')']).unwrap_or(t.len());
    ohms(&t[..k]).map(|e| (e, &t[k..]))
}
pub fn is_network(e: &Expr) -> bool {
    let Some([k, parts @ ..]) = e.args_of("List") else { return false };
    matches!(k.as_str(), Some("series" | "parallel")) && parts.len() > 1 && parts.iter().all(|p| is(p, "ohm") || is_network(p))
}
pub fn said_network(e: &Expr) -> String {
    match e.args_of("List") {
        Some([k, parts @ ..]) => {
            let sign = if k.as_str() == Some("series") { " + " } else { " || " };
            parts.iter().map(|p| if p.is_list() { format!("({})", said_network(p)) } else { said(p) }).collect::<Vec<_>>().join(sign)
        }
        _ => said(e),
    }
}
