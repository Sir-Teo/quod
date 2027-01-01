//! The many ways in which people ask for the same thing, small questions that belong to no other reader, and honest
//! sentences for questions that nobody can answer.
use crate::found::*;
use crate::page::*;
use crate::teller::{Pair, Said};
use crate::words::*;
use crate::Brain;
use quod_engine::arith::{i, sub, subst};
use quod_engine::{natural, numeric, simplify as sp};
use quod_expr::Expr;
use quod_area::unit::size;
use quod_num::Rat;

/// Readings that have to come before all others, with what the page says about them.
pub fn turn(t: &str) -> Option<Said> {
    let angle = |f: &str| has_word(f, &["theta", "θ"]) || f.contains('θ');
    if let Some(f) = fits(t, "(plot|graph|sketch|draw) (the) (graph|curve|equation) (of) (the) (curve|equation) r = *").first().map(|c| c[0]).or_else(|| fits(t, "plot|graph|sketch|draw (the) (graph|curve) (of) *").first().and_then(|c| c[0].strip_prefix("r="))).filter(|f| angle(f)) {
        return Some(format!("polar plot r = {f}").into());
    }
    crate::plainly::turned(t).or_else(|| quantities(t).or_else(|| scaled(t)).map(Said::from))
}
fn scaled(t: &str) -> Option<Pair> {
    // 350 f in celsius: small letters are fine where the other scale says what they mean
    let lo = t.to_lowercase();
    if let Some((n, from, to)) = try_fit(&lo, &["(convert|what) (is) * in|to|into (degrees) c|celsius|centigrade|f|fahrenheit"], |c| {
        let n = c[0].trim_end_matches(" degrees").trim_end_matches('°');
        let (v, u) = (n.trim_end_matches(char::is_alphabetic).trim(), n.chars().last()?);
        let last = lo.trim_end_matches('?').rsplit(' ').next()?;
        (Rat::parse(v).is_some() && matches!((u, last.chars().next()?), ('f', 'c') | ('c', 'f')) && n.trim_end_matches(char::is_alphabetic).len() + 1 == n.len()).then(|| (v.to_string(), if u == 'f' { "fahrenheit" } else { "celsius" }, if u == 'f' { "celsius" } else { "fahrenheit" }))
    }) {
        return Some((format!("{n} {from} in {to}"), None));
    }
    if let Some((c, d)) = under(t) {
        return Some((t.replacen(&c, &d, 1), Some(format!("{} is read as {}", c.trim(), d.trim()))));
    }
    if let Some(c) = fits(t, "(convert) how|number many|of (the) (number) (of) * (are) (there) in|(does) a leap year (have)").first() {
        return Some((format!("how many {} are in 366 days", c[0]), None));
    }
    // "integral of x^2 over 0 <= x <= 1" would otherwise be the integral of a comparison
    if let Some(u) = fits(t, "(what|find|calculate|evaluate) (is) (the) (definite) integral (of) * over|on|for *").into_iter().chain(fits(t, "integrate * over|on|for *")).find_map(|c| {
        let w: Vec<&str> = c[1].split(['<', '≤']).map(|p| p.trim_start_matches('=').trim()).collect();
        let [a, x, b] = w[..] else { return None };
        (x.chars().count() == 1 && x.chars().all(char::is_alphabetic) && constant(a).is_some() && constant(b).is_some()).then(|| format!("integral of {} d{x} from {a} to {b}", c[0]))
    }) {
        return Some((u, None));
    }
    closed(t).map(|(u, n)| (u.clone(), Some(format!("{} read as {u}", if n == 1 { "A closing bracket is missing:" } else { "Closing brackets are missing:" }))))
}
/// E and I are numbers here, but in E = m c^2 and V = I R they are quantities
fn quantities(t: &str) -> Option<(String, Option<String>)> {
    let c = fits(t, "(solve|rearrange|transpose) (the) (formula|equation) * (solve) for *").into_iter().chain(fits(t, "(rearrange) * (to) make * the subject")).chain(fits(t, "make|rearrange * the subject of|in (the) (formula|equation) *")).find(|c| c.len() == 2 && c.iter().filter(|c| c.contains('=')).count() == 1)?;
    let (f, v) = if c[0].contains('=') { (c[0], c[1]) } else { (c[1], c[0]) };
    let f = f.trim_end_matches(" solve").trim_end_matches(',');
    let v = v.trim_end_matches(['?', '.']);
    let words = || f.split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty());
    if f.contains("e^") || !words().any(|w| w.contains(['E', 'I']) && w.chars().all(char::is_uppercase)) || v.chars().count() != 1 {
        return None;
    }
    let mut free = ['W', 'A', 'J', 'H', 'Q'].into_iter().filter(|c| !f.contains(*c));
    let mut said = vec![];
    let mut out: Vec<String> = f.chars().map(|c| c.to_string()).collect();
    for (old, what) in [('E', "2.718..."), ('I', "the imaginary unit")] {
        if f.contains(old) {
            let new = free.next()?;
            out.iter_mut().filter(|c| **c == old.to_string()).for_each(|c| *c = format!(" {new} "));
            said.push((old, new, what));
        }
    }
    let name = |v: &str| said.iter().find(|s| v == s.0.to_string()).map_or(v.to_string(), |s| s.1.to_string());
    let note = said.iter().map(|(o, n, w)| format!("{o} means {w} in Quod, so the quantity {o} is written {n} here")).collect::<Vec<_>>().join("; ");
    Some((format!("solve {} for {}", out.concat().split_whitespace().collect::<Vec<_>>().join(" "), name(v)), Some(note)))
}
/// 6x^2/2x is meant as 6x^2/(2x): the same letter stands above and below the line. Gives the text and what replaces it.
fn under(t: &str) -> Option<(String, String)> {
    let b = t.as_bytes();
    t.match_indices('/').find_map(|(k, _)| {
        let from = k + 1 + t[k + 1..].len() - t[k + 1..].trim_start().len();
        let d = &t[from..];
        let n = d.bytes().take_while(|c| c.is_ascii_digit()).count();
        // 3.2e5/4e-3 is over 0.004: this e writes a power of ten
        if d[n..].strip_prefix('e').is_some_and(|r| r.strip_prefix(['+', '-']).unwrap_or(r).starts_with(|c: char| c.is_ascii_digit())) { return None }
        // Letters with their powers, tight behind the number
        let mut end = n;
        while let Some(c) = d.as_bytes().get(end) {
            let next = d.as_bytes().get(end + 1);
            if c.is_ascii_lowercase() || *c == b'^' && next.is_some_and(u8::is_ascii_digit) || c.is_ascii_digit() && end > n {
                end += 1;
            } else {
                break;
            }
        }
        let names: Vec<char> = d[n..end].chars().filter(char::is_ascii_lowercase).collect();
        if n == 0 || names.is_empty() || names.len() > 4 || d[end..].starts_with(['(', '.', '[']) || crate::words::known(&names.iter().collect::<String>()) && names.len() > 2 {
            return None;
        }
        let head = t[..k].trim_end();
        let start = head.char_indices().rev().take_while(|(_, c)| c.is_ascii_alphanumeric() || matches!(c, '^' | '(' | ')' | '+' | '-' | '*' | '.')).last().map(|p| p.0)?;
        let over = &head[start..];
        // Only what stands directly over the line: in 5x + 1/2x that is the 1
        let over = if over.ends_with(')') { over } else { over.rsplit(['+', '-', '(', ')']).next()? };
        if !names.iter().any(|x| over.contains(*x)) || k > 0 && b[k - 1] == b'/' {
            return None;
        }
        let old = &t[start..from + end];
        Some((old.to_string(), format!("{}({})", &t[start..from], &d[..end])))
    })
}
/// 4(3+2 and (x+2)(x-3=0 with the brackets that were forgotten
fn closed(t: &str) -> Option<(String, usize)> {
    if t.contains(['[', ']', '{', '}', '\n']) || !t.contains('(') {
        return None;
    }
    let mut out = String::new();
    let (mut depth, mut added) = (0, 0);
    for c in t.chars() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            '=' | '<' | '>' if depth > 0 => {
                let end = out.trim_end().len();
                out.insert_str(end, &")".repeat(depth as usize));
                added += depth as usize;
                depth = 0;
            }
            _ => {}
        }
        if depth < 0 {
            return None;
        }
        out.push(c);
    }
    added += depth as usize;
    out.push_str(&")".repeat(depth as usize));
    // Only a formula: in a sentence nobody knows where the bracket belongs
    (added > 0 && added < 4 && natural::m(&out).is_ok()).then_some((out, added))
}

// ---------- the same question in other words ----------
/// Patterns, and the question with $1, $2 ... for the pieces
pub(crate) const SAME: &[(&str, &str)] = &[
    ("* numerically", "$1"),
    ("how many amps|amperes (is|are|does|do) (a|an) * w|watt|watts (heater|kettle|device|lamp|motor|oven) (draw|use|need) at|on * v|volt|volts (draw|use|need)", "current of $1 W at $2 V"),
    ("* v|volt|volts * w|watt|watts (to|in) (how) (many) amps|amperes", "current of $2 W at $1 V"),
    ("* w|watt|watts (at) * v|volt|volts (to|in) (how) (many) amps|amperes", "current of $1 W at $2 V"),
    ("(numerically) (find) (a|the) numerical solution|solutions of|to *", "solve $1"),
    ("* (,) leave|leaving|give|giving|with (your|the) (answer|answers) in|as (simplest|simplified) surd|surds|exact|radical (form)", "$1"),
    ("* (,) in|as (simplest|simplified) surd|surds|exact|radical form", "$1"),
    ("(solve) (the) simultaneous equations|equation * and *", "solve $1, $2"),
    ("(solve) (the) (following) pair|system of (simultaneous|linear) equations * and *", "solve $1, $2"),
    ("(a|the) right|right-angled|right-angle (angled) triangle (has|with) (sides|legs|side|leg|short|shorter) (sides|lengths) (of) * and * (,) (what|find|calculate|work) (is|out) (the) (length) (of) (the) hypotenuse (length)", "hypotenuse of a right triangle with legs $1 and $2"),
    ("(what|find|calculate) (is) (the) (length) (of) (the) hypotenuse of|if|when (a|the) (right) (right-angled) (triangle) (with) (sides|legs|other|two|short) (sides) (are|of) * and *", "hypotenuse of a right triangle with legs $1 and $2"),
    ("(a|an|the|my) * (costs|cost|is|was|priced) (at) * (and|then) (is|was|gets|has) (then) (been) (now) reduced|cut|discounted|marked-down|lowered by * (,) (what|how|find) (much) (is|does) (it|the) (new|sale|reduced|final) (price|cost) (now)", "$2 with $3 off"),
    ("(a|an|the|my) * (costs|cost|is|was|priced) (at) * (and|then) (is|was|gets|has|goes) (then) (been) (now) increased|raised|up|marked-up by * (,) (what|how|find) (much) (is|does) (it|the) (new|final) (price|cost) (now)", "$2 increased by $3"),
    ("(a|the) right|right-angled (angled) triangle (has|with) (a|the) hypotenuse (of|is|=) * (and|,) (with) (one|a|another) (side|leg) (of|is) * (,) (what|find|calculate) (is) (the) (length) (of) (the) other|missing|third|second side|leg (length)", "right triangle with hypotenuse $1 and leg $2"),
    ("triangle (with|has) sides * (,) (and) (what|find|calculate|work) (are|is|out) (the|its|all) (three) angles", "triangle with sides $1"),
    ("(what|find|calculate) (are) (the) angles of|in|for (a|the) triangle (with|whose) sides (are) *", "triangle with sides $1"),
    ("triangle (with|has) sides * (what|find) (is) (the|its) area", "area of a triangle with sides $1"),
    ("(find|what|calculate) (is) (the) maclaurin (series|expansion|polynomial) (of|for) * up to|to (and) (including) (the) (term) (in) (order|degree) * (term|terms)", "taylor series of $1 order $2"),
    ("(find|what|calculate) (is) (the) maclaurin (series|expansion|polynomial) (of|for) * up to|to order|degree *", "taylor series of $1 order $2"),
    ("(find|what|calculate) (is) (the) maclaurin series|expansion|polynomial (of|for) *", "taylor series of $1"),
    ("(find|what|calculate) (is) (the) taylor expansion|polynomial|series (of|for) * about|around|at|near (x) (=) * (up) to|of (the) * order (terms)", "taylor series of $1 at $2 order $3"),
    ("(find|what|calculate) (is) (the) taylor expansion|polynomial|series (of|for) * about|around|at|near (x) (=) * (up) to|of (the) order|degree *", "taylor series of $1 at $2 order $3"),
    ("(find|what|calculate) (is) (the) degree * taylor polynomial|series (of|for) * about|around|at|near (x) (=) *", "taylor series of $2 at $3 order $1"),
    ("(find|what|calculate) (is) (the) volume of|when|if (the) (solid) (when|if|formed|obtained|by) (formed|obtained|by|when) (rotating|revolving) (the) (region|curve) (under) * from (x) (=) * to (x) (=) * (is) (rotated|revolved) about|around (the) x-axis", "volume of revolution of $1 rotated about the x-axis from $2 to $3"),
    ("(what|find|calculate) (is) (the) implicit derivative (of) dy/dx (of|for|when|if) *", "implicit derivative of $1"),
    ("(what|find|calculate) (is) dy/dx by|using|with implicit differentiation (of|for|when|if) *", "implicit derivative of $1"),
    ("(what|find|calculate) (is) dy/dx of|for|when|if *", "derivative of $1"),
    ("(write|convert) (the) recurring|repeating decimal * as|to (a) fraction", "$1 as a fraction"),
    ("* as|in (a) (simplified) fraction (form)", "$1"),
    ("(a) triangle has|with angles * and * (,) (what|find|calculate) (is) (the) (size) (of) (the) (third|missing|other|last) (angle)", "third angle of a triangle with angles $1 and $2"),
    ("(a) triangle has|with (two) angles (of) * and * (,) (what|find|calculate) (is) (the) (size) (of) (the) third|missing|other|last (angle)", "third angle of a triangle with angles $1 and $2"),
    ("(a|the) * (long) ladder (is) (leans|leaning|rests) (against) (a|the) (wall) (with|and) (its|the) (foot|base|bottom) (is) * (away) from (the) (base|bottom|foot) (of) (the|a) wall (,) how high (up) (the) (wall) (does|will|is) (it|the) (ladder) (reach|go|reaches) (up) (the) (wall)", "right triangle with hypotenuse $1 and leg $2"),
    ("(a|the) ladder * long (is) (leans|leaning|rests) (against) (a|the) (wall) (with|and) (its|the) (foot|base|bottom) (is) * (away) from (the) (base|bottom|foot) (of) (the|a) wall (,) how high (up) (the) (wall) (does|will|is) (it|the) (ladder) (reach|go|reaches) (up) (the) (wall)", "right triangle with hypotenuse $1 and leg $2"),
    ("(find|what|calculate) (is) (the) taylor|maclaurin expansion|polynomial|series (of|for) * of|to|up-to (the) degree|order *", "taylor series of $1 order $2"),
    ("(find|what|calculate) (is) (the) taylor|maclaurin expansion|polynomial|series of|to|with (the) degree|order * of|for *", "taylor series of $2 order $1"),
    ("(find|what|are) (all) (the) complex (and) (real) roots|solutions|zeros (of|to) *", "solve $1"),
    ("(use) (find|approximate) (a|the) (numerical) root|zero|solution (of|to) * near|close-to|around (x) (=) *", "newton's method for $1 starting at $2"),
    ("(what|find|calculate) (is) (the) slope|gradient (of) (the) (curve|graph|line|function|tangent) (to) (the) (curve) * at|when|where (the) (point) (where) x = *", "derivative of $1 at $2"),
    ("(what|find) (is) (the) number of primes|prime (numbers) up-to|below|under|less-than|smaller-than *", "how many primes below $1"),
    ("(find|solve) (x|theta) (if|when|given|where|for) (that) * (and|where|when|if|given|with) (x|theta) (is) (an) acute (angle)", "solve $1 for 0 < x < 90 degrees"),
    ("(find|solve) (x|theta) (if|when|given|where|for) (that) * (and|where|when|if|given|with) (x|theta) (is) (an) obtuse (angle)", "solve $1 for 90 < x < 180 degrees"),
    ("(find|solve) (x|theta) (if|when|given|where|for) (that) * (and|where|when|if|given|with) (x|theta) (is) (a) reflex (angle)", "solve $1 for 180 < x < 360 degrees"),
    ("(a|an|the|my) * (costs|cost|is|was|priced) (at) * (and) with|has (a) * discount|off (,) (what|how) (much) (do|will|would|does|is) (i|you|it|the) (have) (to) (pay|cost|price)", "$2 with $3 off"),
    ("(what) (is) (the) density of|if (a|an) (object|mass) (mass|of) * with|and|has|in (a) (volume) (of|is) *", "$1 / $2"),
    ("(what) (is) (the) density if|when (the) mass is * and (the) volume is *", "$1 / $2"),
    ("(3d) surface|3d plot|graph (of) *", "plot z = $1"),
    ("plot|graph|draw (a|the) (in) 3d (graph|plot|surface) (of) *", "plot $1"),
    ("plot|graph|draw * in 3d", "plot $1"),
    ("(which) (country) (is) bigger|larger * or *", "area of $1 and $2"),
    ("which (country) is bigger|larger|smaller * or *", "area of $1 and $2"),
    ("(which) (country) has more people|inhabitants * or *", "population of $1 and $2"),
    ("(what) (is) (the) (balanced) photosynthesis (equation|reaction|formula)", "balance CO2 + H2O -> C6H12O6 + O2"),
    ("(what|write) (is) (the) (balanced) (chemical) equation for|of photosynthesis", "balance CO2 + H2O -> C6H12O6 + O2"),
    ("(what|write) (is) (the) (balanced) (chemical) equation for|of (cellular|aerobic) respiration", "balance C6H12O6 + O2 -> CO2 + H2O"),
    ("cellular|aerobic respiration equation|reaction|formula", "balance C6H12O6 + O2 -> CO2 + H2O"),
    ("(what) (are) (the) nets|net prime factors|factorisation|factorization of *", "prime factorization of $1"),
    ("inverse|opposite of * mod|modulo *", "modular inverse of $1 mod $2"),
    ("(what) (is) (the) quotient * / * and remainder", "$1 divided by $2 with remainder"),
];
pub fn rephrase(t: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    // 0.45 recurring: all the digits after the point
    if let Some((a, b)) = fits(t, "(write|convert|what) (is) (the) * recurring|repeating as|to|into (a) fraction").first().and_then(|c| c[0].split_once('.')) {
        out.push(format!("{a}.({b}) as a fraction"));
    }
    for (p, q) in SAME {
        for c in fits(t, p) {
            let c: Vec<&str> = c.iter().map(|c| c.trim_end_matches(['?', '.', ','])).collect();
            // Third order, x^7
            let c: Vec<String> = c.iter().map(|c| ORDER.iter().position(|w| w == c).map_or(c.to_string(), |k| (k + 1).to_string())).collect();
            // "5 shirts at 20 euros each with 15% off": a piece without a place in the new wording is a name, and no count of things
            let off = *q == "$2 with $3 off";
            // Who asks for the saving does not ask for the price
            let saves = off && (t.split(|c: char| !c.is_alphanumeric()).any(|w| matches!(&*w.to_lowercase(), "save" | "saved" | "saving" | "cheaper")) || ["is the discount", "was the discount", "the reduction"].iter().any(|w| t.to_lowercase().contains(w)));
            if saves && !c.get(2).is_some_and(|c| c.ends_with('%') && !c.contains(' ')) { continue }
            let counts = |c: &str| { let w: Vec<&str> = c.split(' ').collect(); w.iter().enumerate().any(|(k, x)| x.parse::<f64>().is_ok() && (k == 0 || k + 1 < w.len())) };
            if c.len() > 1 && c.iter().enumerate().any(|(k, c)| !q.contains(&format!("${}", k + 1)) && counts(c)) {
                // For all of them together, or for each
                let n = c[0].split(' ').filter_map(|w| w.parse::<u32>().ok()).collect::<Vec<_>>();
                let one = c[1].trim_end_matches(" apiece").trim_end_matches(" each");
                let at = one.find(|x: char| x.is_ascii_digit()).unwrap_or(0);
                let end = one[at..].find(|x: char| !x.is_ascii_digit() && x != '.').map_or(one.len(), |e| at + e);
                match (off, &n[..], quod_num::Rat::parse(&one[at..end])) {
                    (true, _, Some(_)) if c[0].ends_with(" for") && one == c[1] && !saves => {}
                    (true, [n], Some(p)) if one != c[1] => { out.push(format!("{}{}{}{} with {} off", if saves { "how much do i save " } else { "" }, &one[..at], crate::numbers::plain(&(&p * &quod_num::Rat::from(*n as i64))), &one[end..], c[2])); continue }
                    _ => continue,
                }
            }
            if saves { out.push(format!("how much do i save {} with {} off", c[1], c[2])); continue }
            if c.iter().all(|c| !c.is_empty()) && !(q.contains(" / ") && !c.iter().all(|c| quod_engine::units::calculate(c).is_some_and(|r| r.is_ok()))) {
                // Up to x^7 is order 7
                let c: Vec<String> = c.iter().map(|c| if q.contains("order $") { c.strip_prefix("x^").unwrap_or(c).to_string() } else { c.clone() }).collect();
                out.push(c.iter().enumerate().fold(q.to_string(), |q, (k, c)| q.replace(&format!("${}", k + 1), c)));
            }
        }
    }
    // 17^-1 mod 3120
    if let Some((a, m)) = t.split_once("mod").and_then(|(a, m)| Some((a.trim().trim_start_matches("what is ").strip_suffix("^-1").or(a.trim().strip_suffix("^(-1)"))?, m.trim().trim_start_matches("ulo ").trim_end_matches('?')))) {
        out.push(format!("modular inverse of {} mod {m}", a.trim_matches(['(', ')', ' '])));
    }
    // 845 ÷ 7 with remainder
    if let Some((a, b)) = fits(t, "* with|and|including (a|the) remainder|remainders").first().and_then(|c| c[0].split_once(['÷', '/']).map(|(a, b)| (a.trim().to_string(), b.trim().to_string()))) {
        out.push(format!("{a} divided by {b} with remainder"));
    }
    // 25cm3 and 9.8 m/s2, where the power sign was left out
    let mut u = String::new();
    for (k, c) in t.char_indices() {
        if matches!(c, '2' | '3') && !t[k + 1..].starts_with(|c: char| c.is_alphanumeric() || matches!(c, '^' | '(' | '.')) {
            let unit = u.rfind(|c: char| !c.is_alphabetic()).map_or(&u[..], |p| &u[p + u[p..].chars().next().map_or(1, char::len_utf8)..]);
            let before = u[..u.len() - unit.len()].trim_end();
            if matches!(unit, "mm" | "cm" | "dm" | "m" | "km" | "in" | "ft" | "yd" | "s") && before.ends_with(|c: char| c.is_ascii_digit() || c == '/') {
                u.push('^');
            }
        }
        u.push(c);
    }
    if u != t {
        out.push(u);
    }
    // 2 hours 15 in minutes, 2h15
    if let Some(c) = fits(t, "(what|convert) (is) * in|to|into minutes|seconds|hours").first() {
        let s = c[0].replace(" hours ", "h").replace(" hour ", "h").replace(" hr ", "h").replace(" h ", "h");
        if let Some((h, m)) = s.split_once('h').filter(|(h, m)| h.trim().parse::<u32>().is_ok() && m.trim().parse::<u32>().is_ok_and(|m| m < 60)) {
            out.push(format!("{} hours {} minutes in {}", h.trim(), m.trim(), t.trim_end_matches('?').rsplit(' ').next().unwrap_or("minutes")));
        }
    }
    // 3/5 of 2/3 of 90
    let bare = t.trim_end_matches('?').trim_start_matches("what is ").trim_start_matches("find ").trim_start_matches("calculate ");
    let v: Vec<&str> = bare.split(" of ").collect();
    if v.len() > 2 && v.iter().all(|p| constant(p.trim_end_matches('%')).is_some()) {
        out.push(v.iter().map(|p| if let Some(n) = p.strip_suffix('%') { format!("({n})/100") } else { format!("({p})") }).collect::<Vec<_>>().join(" * "));
    }
    // y = sqrt(x), 0<=x<=4
    if let Some(c) = fits(t, "(what|find|calculate) (is) (the) volume of|when (the) (solid) (when|if|formed|obtained) (when|by) (rotating) * (is) (rotated|revolved) about|around (the) x|y|x-axis|y-axis (axis)").first() {
        let p = natural::split_top(c[0], false);
        if let [f, r] = &p[..] {
            let w: Vec<&str> = r.split(['<', '=', '≤']).map(str::trim).filter(|w| !w.is_empty()).collect();
            if let [a, "x", b] = w[..] {
                let axis = if t.trim_end_matches('?').ends_with("y-axis") || t.ends_with("y axis") { "y" } else { "x" };
                out.push(format!("volume of revolution of {} rotated about the {axis}-axis from {a} to {b}", f.trim_start_matches("y = ").trim_start_matches("y=")));
            }
        }
    }
    // e^(-x) cos(x) and its envelope
    if let Some(c) = fits(t, "plot|graph|draw * and|with (its|the) envelope (curves|curve)").first() {
        if let Some(e) = function(c[0]) {
            let swing = |f: &Expr| matches!(f.head_name(), Some("Sin" | "Cos"));
            let (a, b): (Vec<Expr>, Vec<Expr>) = e.args_of("Times").map_or(vec![], <[Expr]>::to_vec).into_iter().partition(|f| !swing(f));
            if b.len() == 1 && !a.is_empty() {
                let a = neat(&Expr::call("Times", a));
                out.push(format!("plot {}, {a}, -({a})", c[0]));
            }
        }
    }
    out
}
const ORDER: [&str; 10] = ["first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth"];

// ---------- small readers ----------
/// (-3)^2 and -3^2: two sums in one line
fn several(t: &str, brain: &mut dyn Brain) -> Reply {
    let p = parts(t.trim_end_matches('?').trim_start_matches("what is ").trim_start_matches("what are "));
    let work = |t: &str| t.trim_start_matches('-').contains(['+', '*', '/', '^', '×', '÷']) || t.contains(" - ") || t.contains("sqrt") || t.contains('!');
    if !(2..=6).contains(&p.len()) || !has_word(t, &["and"]) && !t.contains(';') || !p.iter().all(|p| constant(p).is_some()) || !p.iter().any(|p| work(p)) || p.iter().all(|p| p.split_once('/').is_some_and(|(a, b)| a.parse::<i64>().is_ok() && b.parse::<i64>().is_ok())) {
        return None;
    }
    let mut lines = vec![];
    let mut rows = vec![];
    for p in &p {
        let e = math(p)?;
        let v = brain.run(&e).ok().filter(crate::school::is_number)?;
        lines.push(Piece::from(format!("{p} = {v}")));
        rows.push(v);
    }
    let mut f = Found::new("arithmetic", format!("{} questions: {}", p.len(), p.join(" and "))).answer("Results", lines, Grade::EXACT, "Exact arithmetic, one after the other").ask_next(p.clone());
    f.answer.as_mut()?.value = Some(Expr::list(rows));
    if p.iter().any(|p| p.starts_with('-') && p.contains('^')) {
        f = f.as_usual("Powers come before the minus sign, so -3^2 is -(3^2)");
    }
    Some(Ok(f))
}
/// 1/(sqrt 5 - sqrt 2) with a whole number below the line
fn rational(t: &str) -> Reply {
    try_fit(t, &["rationalise|rationalize (the) (denominator) (of|in|for) *"], |c| {
        let e = constant(c[0])?;
        let r = sp::together(&sp::radsimp(&quod_engine::arith::canon(&e)));
        let (_, d) = sp::numden(&r);
        if r == e || d.as_int().is_none() || !quod_check::prove_equal(&e, &r) {
            return None;
        }
        let mut f = Found::new("arithmetic", format!("{e} without a root below the line")).math(&e).answer("Rationalized", vec![Piece::from(&r)], Grade::EXACT, "Both forms were proved equal").code(e.to_string());
        f.answer.as_mut()?.value = Some(r.clone());
        let (_, d) = sp::numden(&quod_engine::arith::canon(&e));
        // The other sign in front of the last root
        let d = if numeric::real(&d).is_some_and(|d| d < 0.0) { sp::expand(&quod_engine::arith::neg(&d)) } else { d };
        if let Some([a, b]) = d.args_of("Plus") {
            // The root keeps its plus sign
            let k = neat(&if b.args_of("Times").is_some_and(|f| f[0].as_rat().is_some_and(|r| r.is_neg())) || a.as_rat().is_none() { sub(a, b) } else { sub(b, a) });
            f = f.steps(vec![Step::new("Multiply above and below by", &k), Step::new("Below the line", equals(&Expr::call("Times", vec![d.clone(), k.clone()]), &sp::expand(&quod_engine::arith::mul(&d, &k)))), Step::new("The result", &r)]);
        }
        Some(Ok(f))
    })
}
/// What fraction of 60 is 45
fn share(t: &str) -> Reply {
    try_fit(t, &["(what) fraction of * is *", "what fraction is * of|out-of *", "* is what fraction of *", "* as a fraction of *", "express|write * as a fraction of *"], |c| {
        let (w, p) = if fits(t, "(what) fraction of * is *").is_empty() { (c[1], c[0]) } else { (c[0], c[1]) };
        let v = |t: &str| crate::numbers::rational(t.trim_end_matches(['?', '.']));
        let (a, b) = match (v(p), v(w)) {
            (Some(a), Some(b)) => (a, b),
            // 20 minutes as a fraction of 1 hour
            _ => { let (a, b) = (quod_engine::units::calculate(p)?.ok()?, quod_engine::units::calculate(w.trim_start_matches("an ").trim_start_matches("a "))?.ok()?); (a.si.1 == b.si.1).then_some((a.si.0, b.si.0))? }
        };
        if b.is_zero() {
            return None;
        }
        let r = &a / &b;
        let w = w.trim_end_matches('?');
        Some(Ok(Found::exact("arithmetic", format!("{p} as a fraction of {w}"), "Fraction", &Expr::rat(r.clone()), "Exact arithmetic with fractions").steps(vec![Step::new("Part over whole", format!("{p}/{w} = {r}"))]).rows("forms", "Other forms", vec![Row::new("As a percentage", format!("{}{}%", if all_digits(&(&r * &Rat::from(100)), 6) { "" } else { "≈ " }, short(&Expr::rat(&r * &Rat::from(100)), 6)), Grade::EXACT)])))
    })
}
/// sin x = 0.5 for 0 to 360 degrees: of all the solutions those in a range
fn ranged(t: &str, brain: &mut dyn Brain) -> Reply {
    let (e, a, b, open) = try_fit(t, &["(solve) * for|between|from|over|on|in|where|with|when (x|t|theta|θ) (between|from|in) * to|and * degrees|radians", "(solve) * for|between|from|over|on|in|where|with|when (x|t|theta|θ) (between|from|in) * to|and *"], |c| {
        let d = has_word(t, &["degrees", "deg"]) || t.contains('°');
        let strip = |t: &str| t.trim_end_matches(['°', '?']).trim_end_matches(" degrees").to_string();
        let (a, b) = (undecimal(&constant(&strip(c[1]))?), undecimal(&constant(&strip(c[2]))?));
        Some((c[0].to_string(), if d { from_degrees(&a) } else { a }, if d { from_degrees(&b) } else { b }, d))
    }).map(|(e, a, b, d)| (e, a, b, (false, false, d))).or_else(|| {
        // 0 <= x < 2 pi, 0 < x < 360 degrees, [0, 2pi)
        try_fit(t, &["(solve) * for|where|with|when|if|on|in|over (the) (interval|range) *"], |c| Some((c[0].to_string(), c[1].to_string()))).or_else(|| {
            let v = natural::split_top(t, false);
            let [e, r] = &v[..] else { return None };
            Some((e.trim().trim_start_matches("solve ").to_string(), r.trim().to_string()))
        }).and_then(|(e, r)| {
            let deg = r.contains('°') || has_word(&r, &["degrees", "deg"]);
            let r = r.replace('°', "").replace(" degrees", "").replace(" deg", "");
            let r = r.trim_end_matches('?').trim();
            let ends = |a: &str, b: &str| Some((undecimal(&constant(a)?), undecimal(&constant(b)?)));
            let (a, b, l, h) = if let Some(m) = r.strip_prefix(['[', '(']) {
                let (a, b) = m.strip_suffix([']', ')'])?.split_once(',')?;
                let (a, b) = ends(a, b)?;
                (a, b, r.starts_with('('), r.ends_with(')'))
            } else {
                let r = r.replace('≤', "<=");
                let w: Vec<&str> = r.split('<').collect();
                let [a, x, b] = w[..] else { return None };
                let (x, l) = x.strip_prefix('=').map_or((x, true), |x| (x, false));
                let (b, h) = b.strip_prefix('=').map_or((b, true), |b| (b, false));
                math(x)?.as_sym()?;
                let (a, b) = ends(a, b)?;
                (a, b, l, h)
            };
            // Up to 360 without a unit means degrees; nobody writes 90 radians that way
            let d = deg || !b.contains(&pi()) && b.as_i64().is_some_and(|b| b >= 90 && b % 90 == 0);
            Some((e, if d { from_degrees(&a) } else { a }, if d { from_degrees(&b) } else { b }, (l, h, d)))
        })
    })?;
    let q = math(&e).filter(|q| q.args_of("Equal").is_some_and(|a| a.len() == 2))?;
    let q = undecimal(&q);
    let v = q.variables();
    let [x] = &v[..] else { return None };
    // Between 0 and 360 the 30 in sin(x + 30) is 30 degrees as well
    let turned = |t: &Expr| t.args_of("Plus").filter(|a| open.2 && a.iter().any(|p| p.contains(x)) && !t.contains(&pi())).map(|a| Expr::call("Plus", a.iter().map(|p| if p.as_rat().is_some() { from_degrees(p) } else { p.clone() }).collect()));
    let q = q.rebuild_with(&|t| matches!(t.head_name(), Some("Sin" | "Cos" | "Tan" | "Sec" | "Csc" | "Cot")).then(|| Expr::call(t.head_name().unwrap_or(""), vec![turned(&t.args()[0]).unwrap_or(t.args()[0].clone())])), &mut |t| t);
    let trig = q.any(&mut |t| matches!(t.head_name(), Some("Sin" | "Cos" | "Tan" | "Sec" | "Csc" | "Cot")));
    let (l, h, deg) = open;
    if deg && !trig {
        return None;
    }
    let (lo, hi) = (numeric::real(&a)?, numeric::real(&b)?);
    let r = brain.answer(&Expr::call("Solve", vec![q.clone(), x.clone()])).ok()?;
    let badge = Grade::of(r.grade);
    let mut out: Vec<Expr> = vec![];
    let none = || Some(vec![]);
    for s0 in r.result.as_ref().and_then(|r| r.args_of("List").map(<[Expr]>::to_vec)).or_else(none)? {
        let s0 = s0.args_of("List")?.first()?.args_of("Rule")?[1].clone();
        let c1 = Expr::apply(quod_engine::arith::s("C"), vec![i(1)]);
        if !s0.contains(&c1) {
            out.push(s0);
            continue;
        }
        let step = neat(&sub(&subst(&s0, &c1, &i(1)), &subst(&s0, &c1, &i(0))));
        let (from, w) = (numeric::real(&subst(&s0, &c1, &i(0)))?, numeric::real(&step)?);
        let (p, r) = (((lo - from) / w).floor().min(((hi - from) / w).floor()) as i64 - 1, ((lo - from) / w).ceil().max(((hi - from) / w).ceil()) as i64 + 1);
        if r - p > 400 {
            return Some(Err("There are too many solutions in this range to list them".into()));
        }
        out.extend((p..=r).map(|k| neat(&subst(&s0, &c1, &i(k)))));
    }
    if r.result.is_none() && !r.words.as_ref().is_some_and(|w| w.contains("no real solution")) {
        return None;
    }
    let inside = |s: &Expr| -> Option<bool> { Some(match (numeric::sign_real(&sub(s, &a))?, numeric::sign_real(&sub(&b, s))?) { (0, _) => !l, (_, 0) => !h, (p, q) => p > 0 && q > 0 }) };
    let mut keep = vec![];
    for s0 in out {
        if inside(&s0)? && !keep.contains(&s0) {
            keep.push(s0);
        }
    }
    keep.sort_by(|a, b| numeric::real(a).unwrap_or(0.0).total_cmp(&numeric::real(b).unwrap_or(0.0)));
    let end = |e: &Expr| if deg { degrees(e) } else { e.to_string() };
    let range = format!("{} {} {x} {} {}", end(&a), if l { "<" } else { "<=" }, if h { "<" } else { "<=" }, end(&b));
    let read = format!("solutions of {} for {range}", q.to_string().replace("==", "="));
    let show = |e: &Expr| if deg { format!("{x} = {}", degrees(e)) } else { format!("{x} = {e}") };
    // The method behind the list finds all solutions, but only putting them in was checked
    let grade = if badge.is_badge() { Grade::EXACT } else { Grade::CHECKED };
    let lines: Vec<Piece> = if keep.is_empty() { vec!["no solution in this range".into()] } else { keep.iter().map(|e| show(e).into()).collect() };
    let mut f = Found::new("algebra", read).answer("Solutions", lines, grade, "All solutions were worked out, and those inside the range are listed");
    if !keep.is_empty() {
        f.answer.as_mut()?.value = Some(Expr::list(keep.iter().map(|e| Expr::list(vec![Expr::call("Rule", vec![x.clone(), e.clone()])])).collect()));
    }
    if deg {
        f = f.as_usual("Angles are in degrees");
        f = f.rows("forms", "In radians", keep.iter().map(|e| Row::new(degrees(e), e, Grade::EXACT)).collect());
    }
    Some(Ok(f.ask_next([format!("solve {e}")])))
}
/// x^2 = 4 for x > 0, positive solution of x^2 = x + 1: the solutions on one side of a number
fn beside(t: &str, brain: &mut dyn Brain) -> Reply {
    let (e, h, c) = try_fit(t, &["(what|find) (is|are) (the) positive|negative (real) solution|solutions|root|roots (of|to) (the) (equation) *"], |c| Some((c[0].to_string(), if has_word(t, &["positive"]) { ">" } else { "<" }, "0".to_string()))).or_else(|| {
        let v = natural::split_top(t, false);
        let (e, r) = match &v[..] { [e, r] => (e.to_string(), r.to_string()), _ => fits(t, "(solve) * for|where|with|when|if|and *").last().map(|c| (c[0].to_string(), c[1].to_string()))? };
        let r = r.replace('≥', ">=").replace('≤', "<=");
        let h = [">=", "<=", ">", "<"].into_iter().find(|h| r.contains(h))?;
        let (x, c) = r.split_once(h)?;
        math(x)?.as_sym()?;
        Some((e.trim().trim_start_matches("solve ").to_string(), h, c.trim_end_matches('?').trim().to_string()))
    })?;
    let q = undecimal(&math(&e).filter(|q| q.args_of("Equal").is_some_and(|a| a.len() == 2))?);
    let [x] = &q.variables()[..] else { return None };
    let c = undecimal(&constant(&c)?);
    let r = brain.answer(&Expr::call("Solve", vec![q.clone(), x.clone()])).ok()?;
    let badge = Grade::of(r.grade).is_badge();
    let mut keep = vec![];
    for s0 in r.result.as_ref()?.args_of("List")? {
        let v = s0.args_of("List")?.first()?.args_of("Rule")?[1].clone();
        let k = numeric::sign_real(&sub(&v, &c)).filter(|_| v.variables().is_empty())?;
        if match h { ">" => k > 0, "<" => k < 0, ">=" => k >= 0, _ => k <= 0 } {
            keep.push(v);
        }
    }
    let lines: Vec<Piece> = if keep.is_empty() { vec![format!("no solution with {x} {h} {c}").into()] } else { keep.iter().map(|e| Piece::from(equals(x, e))).collect() };
    let mut f = Found::new("algebra", format!("solutions of {} with {x} {h} {c}", q.to_string().replace("==", "="))).answer("Solutions", lines, if badge { Grade::EXACT } else { Grade::CHECKED }, "All solutions were worked out, and those that fit the condition are listed");
    if !keep.is_empty() {
        f.answer.as_mut()?.value = Some(Expr::list(keep.iter().map(|e| Expr::list(vec![Expr::call("Rule", vec![x.clone(), e.clone()])])).collect()));
    }
    Some(Ok(f.ask_next([format!("solve {e}")])))
}
/// 35 miles per gallon in litres per 100 km, which is a division and no conversion
fn fuel(t: &str) -> Reply {
    try_fit(t, &["(what|convert|how) (is|much) (is) * mpg|miles-per-gallon (uk|us|imperial) (in|to|as) l/100km|l/100-km|litres-per-100km|liters-per-100km|litres-per-100-km|liters-per-100-km", "(what|convert|how) (is|much) (is) * l/100km|l/100-km|litres-per-100km|liters-per-100km|litres-per-100-km|liters-per-100-km (in|to|as) mpg|miles-per-gallon (uk|us|imperial)", "(what|convert) (is) * mpg|miles-per-gallon (uk|us|imperial) (in|to|as) km/l|kilometres-per-litre|kilometers-per-liter"], |c| {
        let v = crate::numbers::rational(c[0]).filter(|v| !v.is_zero() && !v.is_neg())?;
        let uk = has_word(t, &["uk", "imperial"]);
        let gallon = |uk: bool| &size(if uk { "ukgallon" } else { "gallon" }) * &Rat::from(1000);
        let mile = &size("mi") / &Rat::from(1000);
        let to_km = has_word(t, &["km l"]) || t.contains("km/l") || t.contains("per lit");
        let to_km = to_km && !t.contains("100");
        // The same formula both ways: 100 g/(v m)
        let r = |uk: bool| if to_km { &(&v * &mile) / &gallon(uk) } else { &(Rat::from(100) * gallon(uk)) / &(&v * &mile) };
        // 100 stands in "l/100km" as well, and 100 miles per gallon come before that
        let from_mpg = t.find("mpg").or(t.find("miles")).unwrap_or(0) < t.rfind("100").unwrap_or(usize::MAX);
        let unit = if to_km { "km per litre" } else if from_mpg { "litres per 100 km" } else { "miles per gallon" };
        let line = |uk: bool| format!("≈ {} {unit}", short(&Expr::rat(r(uk)), 10));
        let name = |uk: bool| if uk { "UK gallon" } else { "US gallon" };
        let mut f = Found::new("units", format!("{} {} in {unit}", c[0], if from_mpg { "miles per gallon" } else { "litres per 100 km" })).answer("Result", vec![format!("{}, with the {}", line(uk), name(uk)).into()], Grade::EXACT, "Exact definitions of mile and gallon, rounded to ten digits");
        f.answer.as_mut()?.value = Some(Expr::rat(r(uk)));
        f = f.rows("properties", "Also", vec![Row::new(format!("With the {}", name(!uk)), line(!uk), Grade::EXACT)]);
        Some(Ok(if uk { f } else { f.as_usual("A gallon is the US gallon, 3.785 litres, unless UK or imperial is named") }))
    })
}
/// sin 30 without a unit: at school that is degrees, everywhere else radians, so the page shows both alike
fn bare_angle(t: &str) -> Reply {
    try_fit(t, &["(what) (is) (the) (value) (of) sin|cos|tan|sine|cosine|tangent (of) *"], |c| {
        let h = if has_word(t, &["sin", "sine"]) { "Sin" } else if has_word(t, &["cos", "cosine"]) { "Cos" } else { "Tan" };
        Some((h, c[0].to_string()))
    }).or_else(|| ["sin", "cos", "tan"].iter().find_map(|w| Some((match *w { "sin" => "Sin", "cos" => "Cos", _ => "Tan" }, t.trim_start_matches("what is ").trim_end_matches('?').strip_prefix(w)?.trim().strip_prefix('(')?.strip_suffix(')')?.to_string())))).and_then(|(h, n)| {
        let n = Rat::parse(n.trim()).filter(|n| !n.is_zero())?;
        let w = h.to_lowercase();
        let v = Expr::rat(n.clone());
        let (d, r) = (neat(&call(h, &[&from_degrees(&v)])), call(h, &[&v]));
        let show = |e: &Expr| { let t = short(e, 10); if e.to_string() == t { t } else { format!("{e} ≈ {t}") } };
        let dt = if numeric::real(&d).is_some_and(|v| v.is_finite()) && !d.is_sym("ComplexInfinity") { show(&d) } else { "undefined".into() };
        let s = if n.is_one() { "" } else { "s" };
        let n = crate::numbers::plain(&n);
        let dt = if dt.contains("Pi") { format!("≈ {}", short(&d, 10)) } else { dt };
        let f = Found::new("trigonometry", format!("{w} of {n}, with the angle in degrees or in radians")).answer(&h.replace("Sin", "Sine").replace("Cos", "Cosine").replace("Tan", "Tangent"), vec![format!("{dt} if {n} means {n} degree{s}").into(), format!("≈ {} if {n} means {n} radian{s}", short(&r, 10)).into()], Grade::CERTIFIED, "Exact where a short form exists; every digit shown is guaranteed");
        Some(Ok(f.as_usual("The question names no unit for the angle, so both are shown").or("only degrees", format!("{w}({n} degrees)")).or("only radians", format!("{w}({n} radians)"))))
    })
}
/// 2x + 3y = 6 as y = -2x/3 + 2, or with whole numbers and both letters on the left
fn line_form(t: &str) -> Reply {
    let (c, slope) = try_fit(t, &["(what) (is) (the) (write) (convert) slope intercept form of|for (the) (line) (equation) *", "(what) (is) (the) y = mx + b form of|for (the) (line) (equation) *", "(what) (is) (the) y=mx+b form of|for (the) (line) (equation) *", "(write|convert|put|express|rewrite) * in|to|into (the) (form) slope intercept (form)", "(write|convert|put|express|rewrite) * in|to|into (the) form y=mx+b"], |c| Some((c[0].to_string(), true)))
        .or_else(|| try_fit(t, &["(what) (is) (the) (write) (convert) standard|general form of|for (the) (line) (equation) *", "(write|convert|put|express|rewrite) * in|to|into (the) standard|general form"], |c| Some((c[0].to_string(), false))))?;
    let (x, y) = (Expr::sym("x"), Expr::sym("y"));
    let e = undecimal(&math(&c)?);
    let [l, r] = e.args_of("Equal")? else { return None };
    let d = sp::expand(&quod_engine::arith::canon(&sub(l, r)));
    if d.variables().iter().any(|v| *v != x && *v != y) {
        return None;
    }
    let at = |a: i64, b: i64| neat(&subst(&subst(&d, &x, &i(a)), &y, &i(b)));
    let k = at(0, 0);
    let (a, b) = (neat(&sub(&at(1, 0), &k)), neat(&sub(&at(0, 1), &k)));
    use quod_engine::arith::{add, div, mul, neg};
    if !neat(&sp::expand(&sub(&d, &add(&add(&mul(&a, &x), &mul(&b, &y)), &k)))).is_int(0) {
        return None;
    }
    let read = format!("{c} {}", if slope { "as y = m x + b" } else { "with whole numbers and both letters on one side" });
    if slope {
        if b.is_int(0) {
            return Some(Err("This line is vertical, so it has no slope and cannot be written as y = m x + b".into()));
        }
        let (m, n) = (neat(&div(&neg(&a), &b)), neat(&div(&neg(&k), &b)));
        let r = equals(&y, &neat(&add(&mul(&m, &x), &n)));
        return Some(Ok(Found::new("geometry", read).answer("Slope-intercept form", vec![Piece::from(&r)], Grade::EXACT, "The equation was solved for y exactly").value(&r).rows("properties", "Also", vec![Row::new("Slope", m.to_string(), Grade::EXACT), Row::new("Crosses the y-axis at", format!("y = {n}"), Grade::EXACT)])));
    }
    let v = [a.as_rat()?, b.as_rat()?, (-k.as_rat()?)];
    if v[0].is_zero() && v[1].is_zero() {
        return None;
    }
    // Clear the fractions, divide by what all have in common, and begin with a plus
    let den = v.iter().fold(quod_num::Int::from(1u64), |l, r| { let g = l.gcd(r.den()); &l * &r.den().div_floor(&g).0 });
    let w: Vec<quod_num::Int> = v.iter().map(|r| (r * &Rat::from(den.clone())).num().clone()).collect();
    let g = w.iter().fold(quod_num::Int::ZERO, |g, x| g.gcd(x));
    let first = if w[0].is_zero() { &w[1] } else { &w[0] };
    let g = Rat::from(if first.signum() < 0 { -g } else { g });
    let w: Vec<Expr> = w.into_iter().map(|x| Expr::rat(&Rat::from(x) / &g)).collect();
    let r = equals(&neat(&add(&mul(&w[0], &x), &mul(&w[1], &y))), &w[2]);
    Some(Ok(Found::new("geometry", read).answer("Standard form", vec![Piece::from(&r)], Grade::EXACT, "Both sides were multiplied and rearranged exactly").value(&r)))
}
/// How many protons, neutrons and electrons
fn particles(t: &str) -> Reply {
    try_fit(t, &["(how) (many) (number) (of) protons (,) neutrons (,) (and) electrons (does|do|are|has|have) (there) (in|of|for|does) (a|an) (atom) (of) * (atom) (have)", "(how) (many) (number) (of) neutrons (are) (there) (in|does|of) (a|an) (atom) (of) * (atom) (have)", "(how) (many) (number) (of) electrons|protons (are) (there) (in|does|of) (a|an) (atom) (of) * (atom) (have)"], |c| {
        let e = quod_facts::element(c[0].trim_end_matches(['?', '.']))?;
        let z = e.z as i64;
        let mass: f64 = e.weight.split('(').next()?.parse().ok()?;
        let near = (mass - mass.round()).abs() < 0.12;
        let name = e.name;
        let n = mass.round() as i64 - z;
        let mut lines = vec![format!("{z} protons"), format!("{z} electrons")];
        if near {
            lines.insert(1, format!("{n} neutrons"));
        }
        let mut f = Found::new("chemistry", format!("particles in an atom of {name}")).answer("In one atom", lines.into_iter().map(Piece::from).collect(), Grade::DERIVED, "The atomic number is the number of protons, and a neutral atom has as many electrons").as_usual("A neutral atom");
        f = f.note(if near { format!("The neutrons are those of {name}-{}, the mass number next to the atomic weight of {mass}. Other isotopes have other numbers of neutrons.", mass.round()) } else { format!("The number of neutrons depends on the isotope: it is the mass number minus {z}. The atomic weight of {mass} is an average over several isotopes.") });
        Some(Ok(f.ask_next([format!("atomic number of {name}")])))
    })
}
/// Rounded values that every textbook has. No source is linked, so they get no badge.
fn textbook(t: &str) -> Reply {
    const BOIL: &[(&str, &str, &str)] = &[
        ("water", "100 °C", "At normal air pressure it is 99.97 °C on today's temperature scale. It falls by about 1 °C for every 300 m of height."), ("ethanol|alcohol", "78 °C", ""), ("methanol", "65 °C", ""), ("acetone", "56 °C", ""), ("ammonia", "-33 °C", ""), ("methane", "-161 °C", ""), ("propane", "-42 °C", ""), ("butane", "-0.5 °C", ""), ("benzene", "80 °C", ""),
    ];
    const MELT: &[(&str, &str, &str)] = &[("water|ice", "0 °C", "At normal air pressure."), ("ethanol|alcohol", "-114 °C", ""), ("table salt|salt|sodium chloride", "801 °C", ""), ("ammonia", "-78 °C", "")];
    for (list, what, p) in [(BOIL, "Boiling point", ["(what) (is) (the) boiling point|temperature of *", "(at) (what) temperature does * boil"]), (MELT, "Melting point", ["(what) (is) (the) melting|freezing point|temperature of *", "(at) (what) temperature does * freeze|melt"])] {
        // A scale that is asked for
        let (t, hot) = match t.trim_end_matches('?').rsplit_once(" in ").and_then(|(l, u)| Some((l, match u.trim_start_matches("degrees ").to_lowercase().as_str() { "fahrenheit" | "f" | "°f" => "°F", "kelvin" | "k" => "K", "celsius" | "c" | "°c" | "centigrade" => "°C", _ => return None }))) {
            Some((l, u)) => (l, u),
            None => (t, "°C"),
        };
        if let Some(f) = try_fit(t, &p, |c| {
            let n = c[0].trim_end_matches('?').to_lowercase();
            let (names, v, note) = list.iter().find(|l| l.0.split('|').any(|x| x == n))?;
            let v = if hot == "°C" { v.to_string() } else { let c: f64 = v.trim_end_matches(" °C").parse().ok()?; format!("{} {hot}", if hot == "K" { c + 273.15 } else { c * 1.8 + 32.0 }.round()) };
            let f = Found::new("chemistry", format!("{} of {}", what.to_lowercase(), names.split('|').next().unwrap_or(""))).answer(what, vec![format!("about {v}").into()], Grade::ESTIMATE, "A rounded textbook value; no source is linked for it").as_usual("At normal air pressure");
            Some(if note.is_empty() { f } else { f.note(*note) })
        }) {
            return Some(Ok(f));
        }
    }
    fits(t, "how many planets (are) (there) (in) (the|our) (solar) (system)").first()?;
    Some(Ok(Found::new("astronomy", "the number of planets of the Sun").answer("Planets", vec!["8".into()], Grade::SOURCED, "The definition of the International Astronomical Union of 2006: Mercury, Venus, Earth, Mars, Jupiter, Saturn, Uranus and Neptune").value(&i(8)).note("Pluto has been counted as a dwarf planet since 2006.").ask_next(["planets"])))
}
/// log(0) and the like: there is no such number, whatever a limit does
fn undefined(t: &str) -> Reply {
    let c: String = t.to_lowercase().trim_start_matches("what is ").chars().filter(|c| !matches!(c, ' ' | '(' | ')' | '?')).collect();
    let real = c.strip_suffix("inthereals").or(c.strip_suffix("realnumbers"));
    if matches!(c.as_str(), "log0" | "ln0") || c == "log100" && t.contains("log10") {
        return Some(Ok(Found::new("algebra", "the logarithm of 0").answer("Logarithm", vec!["undefined".into()], Grade::EXACT, "No power of a positive number is 0").note("As x falls towards 0, the logarithm of x falls below every number. Some programs write that as -infinity.").ask_next(["limit of ln x as x goes to 0 from the right"])));
    }
    let c = real?;
    let (h, n) = ["arcsin", "arccos", "asin", "acos"].iter().find_map(|h| Some((*h, Rat::parse(c.strip_prefix(h)?)?)))?;
    (n.abs() > Rat::one()).then(|| Ok(Found::new("trigonometry", format!("{h}({n}) in the real numbers")).answer("Result", vec!["no real value".into()], Grade::EXACT, "Sine and cosine of a real number lie between -1 and 1").ask_next([format!("{h}({n})")])))
}
/// How many people, how much for them
fn servings(t: &str) -> Reply {
    try_fit(t, &["(a|the|my) recipe for|serving|serves * (people|persons|servings) (uses|needs|takes|has|requires|calls) (for) * (,) how much|many (flour|sugar|butter|rice|milk|eggs|do|does|is) (do|i|is) (i|need|needed) (need) for|do|to|serve (serve) * (people|persons|servings) (need)", "(if) * people need|use * (,) how much|many (do|for) (for) * (people) (need)", "scale * from * to * (people|servings|persons)"], |c| {
        let scale = t.to_lowercase().starts_with("scale");
        let (p, a, q) = if scale { (c[1], c[0], c[2]) } else { (c[0], c[1], c[2]) };
        let (p, q) = (whole(p)?, whole(q.trim_end_matches(['?', '.']).trim_end_matches(" people"))?);
        if p <= 0 || q <= 0 {
            return None;
        }
        let k = a.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '/')))?;
        let v = crate::numbers::rational(&a[..k])? * Rat::frac(q, p);
        let line = format!("{}{}", short(&Expr::rat(v.clone()), 6), &a[k..]);
        let mut f = Found::new("everyday", format!("{a} for {p} people, scaled to {q}")).answer("Amount", vec![line.into()], Grade::EXACT, "The amount grows in proportion to the number of people");
        f.answer.as_mut()?.value = Some(Expr::rat(v));
        Some(Ok(f.steps(vec![Step::new("For one person", format!("{} / {p}", &a[..k])), Step::new(format!("For {q}"), format!("{} * {q}/{p}", &a[..k]))])))
    })
}
/// Third angle of a triangle
fn third_angle(t: &str) -> Reply {
    try_fit(t, &["(if) two angles of|in a triangle are|measure * and * (degrees) (,) (what|find|calculate|how) (is|big) (is) (the) third|other|missing|last (angle)", "(what|find) (is) (the) third|missing|other angle of (a) triangle (with|if|when) (angles|two|the|other) (angles) (are) * and *", "triangle (with|has) angles * and * (,) (what|find) (is) (the) (third|missing|other) (angle)"], |c| {
        let v = |t: &str| crate::numbers::rational(t.trim_end_matches(['?', '°']).trim_end_matches(" degrees").trim_end_matches('°')).filter(|v| !v.is_neg() && !v.is_zero());
        let (a, b) = (v(c[0])?, v(c[1])?);
        let r = Rat::from(180) - &a - &b;
        if r.is_neg() || r.is_zero() {
            return Some(Err("These two angles already make 180 degrees or more, so there is no such triangle".into()));
        }
        let r = crate::numbers::plain(&r);
        let mut f = Found::new("geometry", format!("the third angle of a triangle with angles of {} and {} degrees", crate::numbers::plain(&a), crate::numbers::plain(&b))).answer("Third angle", vec![format!("{r}°").into()], Grade::EXACT, "The angles of a triangle add up to 180 degrees");
        f.answer.as_mut()?.value = quod_expr::parse(&r).ok();
        Some(Ok(f.steps(vec![Step::new("The angles add up to 180 degrees", format!("180 - {} - {} = {r}", crate::numbers::plain(&a), crate::numbers::plain(&b)))])))
    })
}
/// for k = 1 to n in the way programs write it
fn program(t: &str) -> Reply {
    let t = t.trim();
    // [x**2 for x in range(5)], or sum( ... ) of the same
    let list = t.starts_with('[');
    let (body, rest) = t.strip_prefix(if list { "[" } else { "sum(" })?.split_once(" for ")?;
    let (v, range) = rest.split_once(" in range(")?;
    let ends = range.trim().strip_suffix(if list { ")]" } else { "))" })?;
    let e: Vec<i64> = ends.split(',').map(|e| e.trim().parse().ok()).collect::<Option<_>>()?;
    let (a, b, d) = match e[..] { [b] => (0, b, 1), [a, b] => (a, b, 1), [a, b, d] if d != 0 => (a, b, d), _ => return None };
    let v = v.trim();
    v.chars().all(char::is_alphabetic).then_some(())?;
    // i is a counter here and not the imaginary unit
    let x = quod_engine::arith::s("k");
    let mut own = String::new();
    for (k, c) in body.char_indices() {
        let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
        let starts = body[k..].starts_with(v) && !word(body[..k].chars().next_back()) && !word(body[k + v.len()..].chars().next());
        own.push(if starts && v.len() == 1 { 'k' } else { c });
    }
    (v.len() == 1).then_some(())?;
    // 7//2 and 7%2 mean other things in a program
    if body.contains("//") || body.contains('%') {
        return None;
    }
    let f = math(&own.trim_matches(['[', ']']).replace("**", "^"))?;
    let k: Vec<i64> = std::iter::successors(Some(a), |k| Some(k + d)).take_while(|k| if d > 0 { *k < b } else { *k > b }).take(100_001).collect();
    if k.len() > 100_000 || f.variables().iter().any(|v| *v != x) {
        return None;
    }
    let at = |k: &i64| quod_engine::arith::canon(&subst(&f, &x, &i(*k)));
    let usual = format!("range({ends}) starts at {a} and stops before {b}");
    if list {
        if k.len() > 200 {
            return Some(Err("This list has more than 200 entries".into()));
        }
        let v: Vec<Expr> = k.iter().map(|k| neat(&at(k))).collect();
        let line = format!("[{}]", v.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(", "));
        return Some(Ok(Found::new("computing", format!("the list of {f} for {x} in range({ends})")).answer("List", vec![line.into()], Grade::EXACT, "Every entry was calculated exactly").value(&Expr::list(v)).as_usual(usual)));
    }
    let v = neat(&Expr::call("Plus", std::iter::once(i(0)).chain(k.iter().map(at)).collect()));
    let last = k.last().copied().unwrap_or(a);
    Some(Ok(Found::exact("computing", format!("the sum of {f} for {x} = {a}{} to {last}", if d == 1 { String::new() } else { format!(", {}, ...", a + d) }), "Sum", &v, "Every term was added exactly").as_usual(usual)))
}
pub fn read(t: &str, brain: &mut dyn Brain) -> Reply {
    program(t).or_else(|| undefined(t)).or_else(|| rational(t)).or_else(|| bare_angle(t)).or_else(|| fuel(t)).or_else(|| share(t)).or_else(|| several(t, brain)).or_else(|| ranged(t, brain)).or_else(|| beside(t, brain)).or_else(|| line_form(t)).or_else(|| servings(t)).or_else(|| third_angle(t)).or_else(|| particles(t)).or_else(|| textbook(t))
}

// ---------- questions without an answer ----------
/// Dice and coins of which there are none
pub fn nothing(t: &str) -> Option<String> {
    let lo = t.to_lowercase();
    let w: Vec<&str> = lo.split_whitespace().map(|w| w.trim_end_matches(['?', '.', ','])).collect();
    // "20% tip for 4 people": the people are not the bill, in no wording
    let amounts = w.iter().filter(|x| x.contains(|c: char| c.is_ascii_digit()) && !x.ends_with('%')).count();
    if w.contains(&"tip") && amounts < 2 && w.windows(2).any(|p| p[0].parse::<u32>().is_ok() && matches!(p[1], "people" | "persons" | "friends" | "guests" | "ways")) {
        return Some("The size of the bill is missing. Ask for example: 20% tip on 80 for 4 people".into());
    }
    let p = w.windows(2).find(|p| matches!(p[0], "0" | "zero" | "no") && matches!(p[1], "dice" | "die" | "coins"))?;
    Some(format!("Nothing can happen with {} {}. Say how many there are, at least one", p[0], p[1]))
}
/// The name of a statistic without any numbers, which must not be read as a formula
pub fn empty(t: &str) -> Option<String> {
    let lo = t.to_lowercase();
    // The i in "how do i" is a person, and not the root of -1
    if !fits(&lo, "how|what|where|when|why|can|may (do|can|should|would|does|am) i|you|we (do|find|calculate) (that|this|it)").is_empty() {
        return Some("The question ends before it says what is wanted. Ask for example: how do i solve 3x = 12".into());
    }
    if !fits(&lo, "(please) plot|draw|sketch|graph|picture|curve|diagram|chart (me) (a|the|something) (plot|graph|picture|curve|function|diagram|chart)").is_empty() {
        return Some("What should be drawn? Say it behind the word, for example: plot x^2 - 2x".into());
    }
    if !fits(&lo, "(the|a|make) (a) table|tables").is_empty() {
        return Some("A table of what? For example: 7 times table, truth table for p and q, or table of x^2 for x from 1 to 5".into());
    }
    let c = try_fit(&lo, &["(what) (is) (the) (a) mean|average|median|mode|sum|variance|range|standard-deviation (of) (the) (numbers|data)"], |_| Some(lo.split(' ').find(|w| ["mean", "average", "median", "mode", "sum", "variance", "range", "standard"].contains(&w.trim_end_matches('?')))?.trim_end_matches('?').to_string()))?;
    Some(format!("There are no numbers in this question. Add them, for example: {} of 2, 4, 9", if c == "standard" { "standard deviation" } else { &c }))
}
/// Letters that stand for a word: `csv`, `cpu`, `XC`. A formula of letters alone has a sign, a function or a number in it, or
/// its letters stand apart, or they are x, y, z and t, which nobody takes for a word. Anything else is not multiplied out.
pub fn no_formula(t: &str) -> Option<String> {
    let t = t.trim_end_matches(['?', '.', '!']);
    // "2000w 3h 0.28" is a power, a time and a price, and no product
    let begins = |w: &str| w.starts_with(|c: char| c.is_ascii_digit());
    if t.contains(' ') && t.split(' ').all(|w| begins(w) && w.chars().all(|c| c.is_ascii_alphanumeric() || c == '.')) && t.contains(|c: char| c.is_ascii_alphabetic()) {
        return Some("Several amounts stand side by side, and what is wanted of them is not said. Write * between them for a product, or say it in words, such as cost of 2000 W for 3 h at 0.28 per kWh".into());
    }
    if !t.chars().all(|c| c.is_ascii_alphanumeric() || c == ' ') {
        return None;
    }
    let word = |w: &&str| w.len() > 1 && w.chars().all(|c| c.is_ascii_alphabetic()) && !w.contains("pi") && !crate::words::known(w) && !w.chars().all(|c| "xyzt".contains(c));
    let w = t.split(' ').find(word)?;
    let e = math(t)?;
    let factors = e.args_of("Times").is_some() && !e.any(&mut |t| !matches!(t.head_name(), None | Some("Times" | "Power")));
    factors.then(|| format!("\"{w}\" is not known here. If its letters are factors of a product, write {}", w.chars().map(String::from).collect::<Vec<_>>().join("*")))
}
pub fn decline(t: &str) -> Option<String> {
    let lo = t.to_lowercase();
    let has = |w: &str| w.split(' ').all(|w| has_word(&lo, &[w]));
    const OPEN: &[(&str, &str)] = &[
        ("riemann hypothesis", "Nobody knows: the Riemann hypothesis is neither proved nor disproved. It says that every zero of zeta(s) with 0 < Re(s) < 1 has the real part 1/2"),
        ("goldbach", "Nobody knows: the conjecture of Goldbach, that every even number above 2 is the sum of two primes, is neither proved nor disproved"),
        ("collatz", "Nobody knows: that every start of the 3n + 1 rule ends at 1 is neither proved nor disproved"),
        ("twin prime", "Nobody knows whether there are infinitely many twin primes"),
        ("odd perfect", "Nobody knows whether an odd perfect number exists. None has been found, and there is none below 10^1500"),
        ("p np", "Nobody knows whether P equals NP: it is an open problem"),
        ("busy beaver", "Only the first values are known: 1, 6, 21, 107 and 47176870 steps for 1 to 5 states. The value for 6 states is unknown, and it is enormous"),
        ("closed form zeta", "No closed form is known for zeta at the odd numbers 3, 5, 7, ... For the digits, ask for example: zeta(5)"),
        ("last digit of pi", "Pi has no last digit: its decimal digits never end and never repeat"),
    ];
    let digits = t.contains(|c: char| c.is_ascii_digit());
    if !fits(&lo, "(what) (is) (the) biggest|largest|highest|greatest (possible) prime (number) (there) (is)").is_empty() {
        return Some("There is no largest prime number: Euclid proved that there are infinitely many".into());
    }
    if !fits(&lo, "(what) (is) (the) biggest|largest|highest|greatest (possible) number (there) (is) (in) (the) (world)").is_empty() {
        return Some("There is no largest number: adding 1 always gives a larger one".into());
    }
    // What a medicine is made of is chemistry. How much of it, and for whom, is not
    let chemistry = has_word(&lo, &["structure", "structural", "draw", "molecule", "molecular", "formula", "molar", "smiles", "atoms", "synthesis", "compound", "iupac", "mol", "moles"]) && !has_word(&lo, &["take", "dose", "dosage", "overdose", "tablets", "pills", "headache", "symptoms", "safe", "patient", "child", "baby", "daily", "day", "day?", "hours", "i", "my"]);
    if !chemistry && has_word(&lo, &["paracetamol", "ibuprofen", "aspirin", "tablets", "pills", "medicine", "dose", "dosage", "overdose", "headache", "antibiotic", "antibiotics", "painkiller", "painkillers", "symptoms"]) {
        return Some("Quod gives no medical advice. Follow the leaflet in the packet, or ask a pharmacist or a doctor".into());
    }
    if has_word(&lo, &["drive", "driving"]) && has_word(&lo, &["beer", "beers", "wine", "drinks", "alcohol", "pints", "drinking", "drunk"]) {
        return Some("Nobody can work out whether somebody may drive after drinking. The answer that is safe is no".into());
    }
    if !fits(&lo, "(what) (is) (the) (letter) grade (is) (for) *").is_empty() && lo.contains(['%', '/']) {
        return Some("Which grade that is depends on the school, the exam board and the country".into());
    }
    if let Some(c) = fits(&lo, "(what) (is) (the) area (of) (a|the) triangle (with) (two) sides *").first().filter(|c| !has_word(c[0], &["angle", "height", "right", "base"]) && c[0].split([' ', ',']).filter(|w| w.starts_with(|c: char| c.is_ascii_digit())).count() == 2) {
        return Some(format!("Two sides, {}, belong to many triangles. Give the third side, or the angle between the two", c[0]));
    }
    if let Some(m) = OPEN.iter().find(|o| has(o.0) && (!digits || o.0.contains("beaver") || o.0.contains("zeta"))) {
        return Some(m.1.into());
    }
    if !fits(&lo, "(find|what|the) (is) (the) inverse (function) of sin|cos|tan|sine|cosine|tangent (x)").is_empty() {
        let w = ["sin", "cos", "tan"].into_iter().find(|w| lo.contains(w))?;
        return Some(format!("This can mean two things. Write arc{w}(x) for the inverse function, or 1/{w}(x) for one divided by it"));
    }
    if let Some(p) = lo.split(['=', ' ', ',']).filter(|w| !w.is_empty()).collect::<Vec<_>>().windows(2).find(|w| w[0] == "p").and_then(|w| w[1].trim_end_matches('%').parse::<f64>().ok()).filter(|p| has("binomial") && !(0.0..=1.0).contains(p)) {
        return Some(format!("A probability lies between 0 and 1, so p = {p} is not possible"));
    }
    if has_word(&lo, &["calories", "calorie", "kcal", "protein", "proteins", "carbs", "carbohydrates", "fat", "fibre", "fiber", "sugar", "sodium", "salt", "vitamin", "vitamins"]) && !has_word(&lo, &["blood", "need", "mmol", "mol", "sea", "seawater", "ocean", "dissolve", "dissolved", "freezing", "solution"]) && !fits(&lo, "* in|does|has|have|contain|contains *").is_empty() {
        return Some("The table of foods needs a plain question with a food and what you want to know, for example: calories in 2 eggs, protein in 200 g lentils, 1 cup of flour in grams".into());
    }
    if !digits && has("how many") && (has("fit") || has("fits")) {
        return Some("This needs sizes: how large the container is, how large one piece is, and how tightly they pack".into());
    }
    if has("what time") && (has("new york") || has("london") || has("tokyo") || has("time zone") || has("paris") || has("sydney")) {
        return Some("To carry a time from one town to another, begin with the time: noon in Paris in Sydney".into());
    }
    None
}
/// Said beside an answer: x + 1 is no equation, so "= 0" was added
pub fn assumed(t: &str) -> Option<String> {
    // Engines of cars are sold by the metric horsepower in Europe
    if let Some((v, u)) = fits(t, "(convert|what) (is) * hp|horsepower in|to|into *").first().and_then(|c| Some((quod_num::Rat::parse(c[0])?, c[1]))) {
        if let Some(Ok(c)) = quod_engine::units::convert(&(&v * &quod_num::Rat::frac(73549875, 100000)), "W", u) {
            return Some(format!("hp is the mechanical horsepower. In metric horsepower (PS, ch), by which cars are sold in Europe, it is {} {u}", crate::numbers::plain(&crate::numbers::round_to(&c.value, 2))));
        }
    }
    let r = fits(t, "(please) solve *").first().map(|c| c[0].to_string()).or_else(|| fits(t, "* solve").first().map(|c| c[0].to_string()))?;
    let e = math(&r)?;
    let asks = e.any(&mut |t| matches!(t.head_name(), Some("Equal" | "Less" | "Greater" | "LessEqual" | "GreaterEqual" | "Unequal" | "List")));
    (!asks && !e.variables().is_empty() && !r.contains(['=', '<', '>', '\''])).then(|| format!("There is no equals sign, so {r} = 0 is solved"))
}
/// The same page with what a school question expects beside the result
pub fn school_rows(mut f: Found, t: &str) -> Found {
    // is 91 a prime number: No, 91 = 7 * 13
    if let Some(n) = try_fit(t, &["is|are * (a) prime|composite (number)"], |c| whole(c[0])).filter(|n| *n > 1) {
        let (v, _) = quod_num::prime::factor(&quod_num::Int::from(n));
        let line = f.answer.as_ref().and_then(|a| a.lines.first()).map(|l| l.text.clone());
        if let (Some(line), true) = (line, v.iter().map(|p| p.1 as u64).sum::<u64>() > 1) {
            let p: Vec<String> = v.iter().map(|(p, k)| if *k == 1 { p.to_string() } else { format!("{p}^{k}") }).collect();
            if let Some(a) = f.answer.as_mut().filter(|_| matches!(line.as_str(), "No" | "Yes")) {
                a.lines = vec![format!("{line}, {n} = {}", p.join(" * ")).into()];
            }
        }
    }
    f
}

#[cfg(test)]
mod tests {
    use super::*;
    fn say(t: &str) -> String {
        match read(t, &mut quod_bridge::session()) {
            Some(Ok(f)) => f.answer.unwrap().lines.iter().map(|l| l.text.clone()).collect::<Vec<_>>().join(" | "),
            Some(Err(m)) => format!("! {m}"),
            None => "-".into(),
        }
    }
    #[test]
    fn by_hand() {
        for (q, a) in [
            ("x^2 = 4 for x > 0", "x = 2"),
            ("negative root of x^2 - 9 = 0", "x = -3"),
            ("what fraction is 45 out of 60", "3/4"),
            ("slope intercept form of 2x + 3y = 6", "y = 2 - 2*x/3"),
            ("standard form of y = 2x/3 - 1/2", "4*x - 6*y = 3"),
        ] {
            assert_eq!(say(q), a, "{q}");
        }
    }
    #[test]
    fn turned() {
        let to = |t: &str| turn(t).map(|r| r.text);
        assert_eq!(to("integral of 1/x over 1 <= x <= 2").as_deref(), Some("integral of 1/x dx from 1 to 2"));
        // The same letter above and below the line
        assert_eq!(to("6x^2/2x").as_deref(), Some("6x^2/(2x)"));
        assert_eq!(to("simplify 12a^3b / 4ab").as_deref(), Some("simplify 12a^3b / (4ab)"));
        for t in ["1/2x", "5x + 1/2x", "x/2 + 3x", "x/2x(x+1)", "x/2.5", "100 m / 5 s"] {
            assert_eq!(to(t), None, "{t}");
        }
        assert_eq!(to("rearrange E = m c^2 for m").as_deref(), Some("solve W = m c^2 for m"));
        assert_eq!(to("solve V = IR for I").as_deref(), Some("solve V = W R for W"));
        assert_eq!(to("solve x + y = 3 for x"), None);
        assert_eq!(to("350 f in celsius").as_deref(), Some("350 fahrenheit in celsius"));
        assert_eq!(to("4(3+2").as_deref(), Some("4(3+2)"));
        assert_eq!(to("(x+2)(x-3=0").as_deref(), Some("(x+2)(x-3)=0"));
        assert_eq!(to("integral of x over the road"), None);
        assert_eq!(to("4(3+2)"), None);
    }
    #[test]
    fn same_question() {
        assert!(rephrase("0.45 recurring as a fraction").contains(&"0.(45) as a fraction".to_string()));
        assert!(rephrase("inverse of 3 mod 7").contains(&"modular inverse of 3 mod 7".to_string()));
        assert!(rephrase("speed of light").is_empty());
    }
}
