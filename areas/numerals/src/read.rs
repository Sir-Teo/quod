//! What people type for a number, a base, a place or a numeral. A reader that is not sure gives nothing, so that nobody gets
//! the answer to another question.
use quod_area::{draw, unit};
use quod_expr::Expr;
use quod_num::{Int, Rat};

/// Larger numbers are not written out while somebody types.
const BITS: u64 = 40_000;
/// The value of a formula without letters, if it is a fraction of a bearable size: `2^10`, `5!`, `3/4 + 1`.
pub fn worked(e: &Expr) -> Option<Rat> {
    if let Some(r) = e.as_rat() {
        return Some(r);
    }
    let all = || e.args().iter().map(worked).collect::<Option<Vec<_>>>();
    let small = |r: &Rat| (r.num().bits() + r.den().bits()) as u64;
    let v = match e.head_name()? {
        "Plus" => all()?.iter().fold(Rat::zero(), |a, b| &a + b),
        "Times" => all()?.iter().fold(Rat::one(), |a, b| &a * b),
        "Power" => match &all()?[..] {
            [b, n] if n.is_int() && !(b.is_zero() && !(n > &Rat::zero())) => {
                let k = n.to_i64()?;
                if small(b).saturating_mul(k.unsigned_abs()) > BITS { return None } else { b.pow(k) }
            }
            _ => return None,
        },
        "Factorial" => match &all()?[..] { [n] => Rat::from(Int::factorial(n.num().to_u64().filter(|k| n.is_int() && *k < 3000)?)), _ => return None },
        _ => return None,
    };
    (small(&v) <= 4 * BITS).then_some(v)
}
/// A number, also one that is not written out, such as Sqrt[2] or Pi.
pub fn is_figure(e: &Expr) -> bool {
    const F: &[&str] = &["Plus", "Times", "Power", "Sqrt", "Cbrt", "Log", "Exp", "Sin", "Cos", "Tan", "ArcSin", "ArcCos", "ArcTan", "Factorial"];
    const C: &[&str] = &["Pi", "E", "GoldenRatio", "EulerGamma", "Catalan"];
    draw::num(e).is_some() || !e.any(&mut |t| match t.head_name() {
        _ if t.is_number() || t.as_sym().is_some_and(|s| C.contains(&s.name()) || F.contains(&s.name())) => false,
        h => !h.is_some_and(|h| F.contains(&h)),
    })
}
/// `1,234,567`, `3 1/2`, `1.5 x 10^6`, `0xff`, `2.5 million`, `twenty-three`, `pi`, `sqrt(2)`, `2^10`
pub fn figure(t: &str) -> Option<Expr> {
    let t = t.trim().replace('−', "-");
    if t.is_empty() || t.contains(['%', '"', '[', '{', ':', '=', '$']) || t.contains("...") || date_like(&t).is_some() || binary_formula(&t).is_some() {
        return None;
    }
    if let Some(e) = unit::typed(&t).filter(Expr::is_number) {
        return Some(e);
    }
    if let Some(n) = prefixed(&t).and_then(|p| from_base(&p, prefix(&p)?.1)) {
        return Some(Expr::rat(n));
    }
    let digit = |c: char| c.is_ascii_digit();
    if let Some((a, b)) = t.split_once(' ').filter(|(a, b)| b.contains('/') && a.trim_start_matches('-').chars().all(digit) && b.chars().all(|c| digit(c) || c == '/')) {
        let (n, r) = (Int::parse(a)?, Rat::parse(b).filter(|r| *r < Rat::one() && !r.is_neg())?);
        return Some(Expr::rat(if a.starts_with('-') { Rat::from(n) - r } else { Rat::from(n) + r }));
    }
    if let Some(r) = in_words(&t) {
        return Some(Expr::rat(r));
    }
    if let Some(r) = ["minus ", "negative "].iter().find_map(|p| t.strip_prefix(p)).and_then(figure) {
        return r.as_rat().filter(|r| !r.is_neg()).map(|r| Expr::rat(-r));
    }
    // 2024-12-24 is a day and 555-123 a telephone, 1 2 3 are several numbers, and none of them is one to work out
    let bytes: Vec<char> = t.chars().collect();
    let joined = |c: char| bytes.windows(3).filter(|w| digit(w[0]) && w[1] == c && digit(w[2])).count();
    if joined('-') > 1 || joined('/') > 1 || joined(' ') > 0 || joined('-') > 0 && bytes.iter().filter(|c| digit(**c)).count() > 6 {
        return None;
    }
    let low = t.to_lowercase().replace('×', "*").replace('÷', "/").replace(" x 10^", "*10^").replace(") x ", ")*").replace(" x (", "*(").replace("π", "pi");
    let low = ["the square root of ", "square root of ", "root of ", "sqrt "].iter().find_map(|p| low.strip_prefix(p)).map_or(low.clone(), |r| format!("sqrt({r})"));
    // 7/0 is no number
    let e = quod_expr::parse_math(&low).ok().filter(|e| !e.any(&mut |t| t.args_of("Power").is_some_and(|a| a[0].as_int().is_some_and(|b| b.is_zero()))))?;
    if let Some(r) = worked(&e) {
        return Some(Expr::rat(r));
    }
    Some(e).filter(|e| is_figure(e) && (low.chars().any(digit) || matches!(low.as_str(), "pi" | "e" | "phi" | "goldenratio")))
}
pub fn whole(t: &str) -> Option<Expr> {
    figure(t).filter(|e| e.as_int().is_some())
}

// ---------- numbers in words ----------
pub const SMALL: [&str; 20] = ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen"];
pub const TENS: [&str; 10] = ["", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];
/// 1000^(k + 1) in the short scale, which English has everywhere today.
pub const LARGE: [&str; 21] = ["thousand", "million", "billion", "trillion", "quadrillion", "quintillion", "sextillion", "septillion", "octillion", "nonillion", "decillion", "undecillion", "duodecillion", "tredecillion", "quattuordecillion",
    "quindecillion", "sexdecillion", "septendecillion", "octodecillion", "novemdecillion", "vigintillion"];
/// How many zeros the number of this name has.
pub fn zeros(name: &str) -> Option<u64> {
    let w = name.trim().to_lowercase();
    let w = ["a ", "one ", "an "].iter().find_map(|p| w.strip_prefix(p)).unwrap_or(&w);
    let w = if w.ends_with("ions") || w == "thousands" || w == "googols" { &w[..w.len() - 1] } else { w };
    let w = match w { "tens" => "ten", "hundreds" => "hundred", "lakhs" => "lakh", "crores" => "crore", w => w };
    match w { "ten" => Some(1), "lakh" => Some(5), "crore" => Some(7), "hundred" => Some(2), "googol" => Some(100), "centillion" => Some(303), w => LARGE.iter().position(|l| *l == w).map(|k| 3 * (k as u64 + 1)) }
}
/// `two hundred and five`, `minus three point one four`, `2.5 million`, `half a million`, `a dozen`
pub fn in_words(t: &str) -> Option<Rat> {
    let low = t.trim().to_lowercase().replace(['-', ','], " ");
    let mut w: Vec<&str> = low.split_whitespace().collect();
    if t.trim().starts_with('-') || !w.iter().any(|w| w.chars().any(char::is_alphabetic)) {
        return None;
    }
    let neg = matches!(w[0], "minus" | "negative") && { w.remove(0); true };
    let sign = |r: Rat| if neg { -r } else { r };
    if w.first() == Some(&"half") && w.get(1) == Some(&"a") {
        return Some(sign(count(&w[1..])? * Rat::frac(1, 2))).filter(|_| w.len() == 3);
    }
    if let Some(k) = w.iter().position(|w| *w == "point") {
        let unit = |w: &&str| SMALL[..10].iter().position(|s| s == w).or((*w == "oh").then_some(0));
        let d = w[k + 1..].iter().map(unit).collect::<Option<Vec<_>>>().filter(|d| !d.is_empty() && d.len() < 60)?;
        let whole = if k == 0 { Rat::zero() } else { count(&w[..k])? };
        return Some(sign(d.iter().rev().fold(Rat::zero(), |s, d| (s + Rat::from(*d as i64)) * Rat::frac(1, 10)) + whole));
    }
    count(&w).map(sign)
}
fn count(w: &[&str]) -> Option<Rat> {
    let from = |n: usize| Rat::from(n as i64);
    let (mut total, mut group, mut open) = (Rat::zero(), Rat::zero(), false);
    // What may still follow: below `room` in this group, and only names smaller than the last
    let (mut room, mut last) = (1000usize, usize::MAX);
    let (mut k, mut joined) = (0, false);
    while k < w.len() {
        let t = w[k];
        let one = matches!(t, "a" | "an") && !open && w.get(k + 1).is_some_and(|n| matches!(*n, "hundred" | "dozen") || zeros(n).is_some());
        if t == "and" {
            if !(open && room == 100 || !open && k > 0) || k + 1 == w.len() || joined {
                return None;
            }
            joined = true;
            k += 1;
            continue;
        } else if one || SMALL.contains(&t) {
            let n = if one { 1 } else { SMALL.iter().position(|s| *s == t)? };
            if open && (n == 0 || n >= room) || room == 1 {
                return None;
            }
            group = group + from(n);
            room = 1;
        } else if let Some(n) = TENS.iter().skip(2).position(|s| *s == t).map(|n| n + 2) {
            if room < 100 {
                return None;
            }
            group = group + from(10 * n);
            room = 10;
        } else if t == "hundred" && open && room != 100 && group < from(100) && !group.is_zero() {
            group = group * from(100);
            room = 100;
        } else if t == "dozen" && (open || k == 0) && k + 1 == w.len() {
            return Some(if open { group } else { from(1) } * from(12) + total);
        } else if let Some(z) = zeros(t).filter(|z| *z > 2) {
            let n = if t == "googol" { 100 } else { z as usize };
            if !open || n >= last || group.is_zero() {
                return None;
            }
            total = total + group * Rat::from(10).pow(z as i64);
            (group, room, last) = (Rat::zero(), 1000, n);
            open = false;
            joined = false;
            k += 1;
            continue;
        } else if k == 0 && w.len() > 1 {
            // 2.5 million
            group = Rat::parse(t).filter(|r| !r.is_neg())?;
            zeros(w[1]).filter(|z| *z > 2)?;
        } else {
            return None;
        }
        joined = false;
        open = true;
        k += 1;
    }
    (open || last < usize::MAX).then(|| total + group)
}
/// Also what is said and is not a plain number: `million`, `three and a half`, `two thirds`, and years as `nineteen eighty-four`
pub fn spoken(t: &str) -> Option<Rat> {
    const PARTS: [(&str, i64); 9] = [("half", 2), ("third", 3), ("quarter", 4), ("fourth", 4), ("fifth", 5), ("sixth", 6), ("eighth", 8), ("tenth", 10), ("hundredth", 100)];
    let low = t.trim().to_lowercase().replace('-', " ");
    if let Some(r) = in_words(t) {
        return Some(r);
    } else if let Some(z) = zeros(&low) {
        return Some(Rat::from(10).pow(z as i64));
    }
    // two and a half million
    if let Some((n, z)) = low.rsplit_once(' ').and_then(|(a, b)| Some((a, zeros(b).filter(|z| *z > 2)?))).filter(|(n, _)| n.contains(" and a ")) {
        return Some(spoken(n)? * Rat::from(10).pow(z as i64));
    }
    let (rest, last) = low.rsplit_once(' ').unwrap_or(("", &low));
    if let Some((_, d)) = PARTS.iter().find(|(w, _)| *w == last.trim_end_matches('s') || last == "halves" && *w == "half") {
        let (whole, n) = rest.split_once(" and ").unwrap_or(("zero", rest));
        let n = if matches!(n, "a" | "an" | "") { Rat::one() } else { in_words(n)? };
        return Some(in_words(whole)? + n * Rat::frac(1, *d));
    }
    let (a, b) = low.split_once(' ')?;
    let (c, y) = (in_words(a)?.to_i64()?, in_words(b)?.to_i64()?);
    ((11..21).contains(&c) && (10..100).contains(&y)).then(|| Rat::from(100 * c + y))
}
pub fn number_words(t: &str) -> Option<Expr> {
    spoken(t).map(|_| Expr::str(t.trim()))
}

// ---------- bases ----------
pub fn is_base(e: &Expr) -> bool {
    e.as_i64().is_some_and(|b| (2..=36).contains(&b))
}
pub fn base(t: &str) -> Option<Expr> {
    let low = t.trim().to_lowercase();
    let low = low.strip_prefix("base ").or(low.strip_prefix("base-")).unwrap_or(&low);
    let n = match low { "binary" => 2, "ternary" => 3, "octal" | "oct" => 8, "decimal" | "denary" => 10, "duodecimal" | "dozenal" => 12, "hexadecimal" | "hex" => 16, "vigesimal" => 20, n => n.parse().ok()? };
    Some(Expr::from(n)).filter(is_base)
}
/// The digits behind `0x`, `0b` or `0o`, and the base.
fn prefix(t: &str) -> Option<(&str, u32)> {
    let u = t.strip_prefix('-').unwrap_or(t);
    let b = match u.get(..2)? { "0x" | "0X" => 16, "0b" | "0B" => 2, "0o" | "0O" => 8, _ => return None };
    Some((&u[2..], b))
}
/// `0xff`
pub fn prefixed(t: &str) -> Option<String> {
    let t = t.trim();
    from_base(t, prefix(t)?.1).map(|_| t.to_string())
}
pub fn are_digits(t: &str) -> bool {
    from_base(t, 36).is_some()
}
/// Digits in some base, which have a digit among them or are letters up to f only: `1011`, `ff`, `0110 1001`, `1a.8`
pub fn digits(t: &str) -> Option<Expr> {
    let t = t.trim();
    let body = t.strip_prefix('-').unwrap_or(t);
    let ok = !body.is_empty() && body.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | ' ' | '_'));
    let binary = body.chars().all(|c| matches!(c, '0' | '1' | ' '));
    (ok && (!body.contains(' ') || binary) && (body.chars().any(|c| c.is_ascii_digit()) || body.chars().all(|c| c.is_ascii_hexdigit()))).then(|| Expr::str(t))
}
/// The number that these digits stand for; `None` if one of them does not exist in this base.
pub fn from_base(t: &str, b: u32) -> Option<Rat> {
    let neg = t.starts_with('-');
    let body = prefix(t).filter(|p| p.1 == b).map_or(t.trim_start_matches('-'), |p| p.0);
    let (mut n, mut places, mut seen, mut point) = (Int::from(0), 0, false, false);
    for c in body.chars().filter(|c| !matches!(c, ' ' | '_')) {
        if c == '.' && !point {
            point = true;
            continue;
        }
        n = &(&n * &Int::from(b as i64)) + &Int::from(c.to_digit(b)? as i64);
        places += point as u64;
        seen = true;
    }
    let r = Rat::new(n, Int::from(b as i64).pow(places));
    seen.then(|| if neg { -r } else { r })
}

/// `3, 9, 1`, `3 9 1` or `391`: digits on cards, two or more of them.
pub fn cards(t: &str) -> Option<Expr> {
    let ok = t.chars().all(|c| c.is_ascii_digit() || matches!(c, ',' | ' ') || c.is_alphabetic()) && t.replace(" and ", " ").split([',', ' ']).all(|p| p.len() < 2 && p.chars().all(|c| c.is_ascii_digit()) || !t.contains([',', ' ']) && p.bytes().all(|b| b.is_ascii_digit()));
    let v: Vec<i64> = t.chars().filter_map(|c| c.to_digit(10)).map(i64::from).collect();
    Some(Expr::ints(v)).filter(|e| ok && is_cards(e) && e.len() > 1)
}
pub fn is_cards(e: &Expr) -> bool {
    e.is_list() && (1..=60).contains(&e.len()) && e.args().iter().all(|d| d.as_i64().is_some_and(|d| (0..10).contains(&d)))
}

// ---------- places ----------
/// The power of ten of a place: `tens` is 1, `hundredths` -2.
pub fn place(t: &str) -> Option<Expr> {
    let low = t.trim().to_lowercase().replace('-', " ");
    let w = low.trim_end_matches('s');
    let up = ["one", "ten", "hundred", "thousand", "ten thousand", "hundred thousand", "million", "ten million", "hundred million", "billion"];
    let down = ["", "tenth", "hundredth", "thousandth", "ten thousandth", "hundred thousandth", "millionth"];
    let k = if w == "unit" { Some(0) } else { up.iter().position(|u| *u == w).map(|k| k as i64).or(down.iter().skip(1).position(|d| *d == w).map(|k| -(k as i64) - 1)) };
    k.map(Expr::from)
}
/// `3-digit`, `three digit`, `3 digits`
pub fn digit_count(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase().replace('-', " ");
    few(["digits", "digit"].iter().find_map(|w| t.strip_suffix(w))?).filter(|n| !n.is_int(0))
}
/// Into how many parts the whole is cut: 4 for quarters
pub fn part(t: &str) -> Option<i64> {
    const PARTS: [&str; 9] = ["halves", "thirds", "quarters", "fifths", "sixths", "sevenths", "eighths", "ninths", "tenths"];
    match t.trim().to_lowercase().as_str() { "fourths" => Some(4), "twelfths" => Some(12), "sixteenths" => Some(16), "hundredths" => Some(100), "thousandths" => Some(1000), w => PARTS.iter().position(|p| *p == w).map(|k| k as i64 + 2) }
}
/// `ten`, `10`, `whole number`, `hundredth`, `quarter`, `0.05`, `cent`: what to round to.
pub fn step(t: &str) -> Option<Expr> {
    let low = t.trim().to_lowercase();
    match low.as_str() {
        "whole number" | "integer" | "whole" | "unit" | "one" | "dollar" | "euro" | "pound" => return Some(Expr::from(1)),
        "half" => return Some(Expr::frac(1, 2)),
        "quarter" => return Some(Expr::frac(1, 4)),
        "third" => return Some(Expr::frac(1, 3)),
        "eighth" => return Some(Expr::frac(1, 8)),
        "cent" | "penny" => return Some(Expr::frac(1, 100)),
        "five" => return Some(Expr::from(5)),
        _ => {}
    }
    place(&low).and_then(|k| k.as_i64()).map(|k| Expr::rat(Rat::from(10).pow(k))).or_else(|| unit::typed(&low)).filter(is_step)
}
pub fn is_step(e: &Expr) -> bool {
    e.as_rat().is_some_and(|r| r > Rat::zero())
}
/// `3`, `three`, for a number of places
pub fn few(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase();
    SMALL.iter().position(|w| *w == t).map(|k| Expr::from(k as i64)).or_else(|| t.parse::<i64>().ok().map(Expr::from)).filter(is_few)
}
pub fn is_few(e: &Expr) -> bool {
    e.as_i64().is_some_and(|n| (0..=1000).contains(&n))
}
/// `2dp`, `2 d.p.`
pub fn places(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase();
    ["dp", "d.p", "d.p."].iter().find_map(|s| t.strip_suffix(s)).and_then(|n| few(n.trim()))
}
/// `2sf`, `3 s.f.`, `3 sig figs`
pub fn figures(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase();
    ["sf", "s.f", "s.f.", "sig fig", "sig figs", "sig. fig", "sig. figs"].iter().find_map(|s| t.strip_suffix(s)).and_then(|n| few(n.trim()))
}
/// `100th`, `third`
pub fn position(t: &str) -> Option<Expr> {
    const NAMES: [&str; 12] = ["first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth", "eleventh", "twelfth"];
    let t = t.trim().to_lowercase();
    let n = NAMES.iter().position(|n| *n == t).map(|k| k as i64 + 1).or_else(|| ["st", "nd", "rd", "th"].iter().find_map(|s| t.strip_suffix(s))?.replace(',', "").parse().ok());
    n.map(Expr::from).filter(is_position)
}
pub fn is_position(e: &Expr) -> bool {
    e.as_int().is_some_and(|n| !n.is_neg() && !n.is_zero())
}
/// `8`, `8-bit`, `8 bits`
pub fn width(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase();
    let n = ["-bit", " bits", " bit", "bit", "-bits"].iter().find_map(|s| t.strip_suffix(s)).unwrap_or(&t);
    n.parse::<i64>().ok().map(Expr::from).filter(is_width)
}
pub fn is_width(e: &Expr) -> bool {
    e.as_i64().is_some_and(|n| (1..=4096).contains(&n))
}
/// A decimal exactly as it was typed, because the zeros at its end count.
pub fn written(t: &str) -> Option<Expr> {
    let t = t.trim();
    let body = t.strip_prefix('-').unwrap_or(t);
    let (m, e) = body.split_once(['e', 'E']).unwrap_or((body, "0"));
    let fine = m.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | ',')) && m.chars().any(|c| c.is_ascii_digit()) && m.matches('.').count() < 2 && e.parse::<i32>().is_ok();
    (fine && unit::typed(body).is_some()).then(|| Expr::str(t))
}
pub fn is_written(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| written(t).is_some())
}

// ---------- Roman ----------
/// Letters of Roman numerals and nothing else, all large or all small.
pub fn roman(t: &str) -> Option<Expr> {
    let t = t.trim();
    let of = |s: &str| !t.is_empty() && t.chars().all(|c| s.contains(c));
    (of("IVXLCDM") || of("ivxlcdm")).then(|| Expr::str(t.to_uppercase()))
}
/// `XIV` by itself: only what is a numeral by the rules and no abbreviation such as CD or DC.
pub fn plainly_roman(t: &str) -> Option<Expr> {
    let t = t.trim();
    let ok = t.len() > 1 && t.contains(['X', 'V', 'I']) && !["MIX", "DIV", "CV", "DV", "LV", "MV", "DX", "DI", "LI", "CI", "MI"].contains(&t) && t.chars().all(|c| "IVXLCDM".contains(c)) && crate::write::is_roman(t);
    ok.then(|| Expr::call("RomanNumber", vec![Expr::str(t)]))
}

// ---------- what only looks like a number ----------
/// `2024-12-24`, `12/24/2024`, `24.12.2024`, `12:30`, `3:45 pm`
pub fn date_like(t: &str) -> Option<Expr> {
    let t = t.trim();
    let part = |p: &str| (1..5).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_digit());
    let v = |c: char| t.split(c).collect::<Vec<_>>();
    let day = ['-', '/', '.'].iter().any(|c| v(*c).len() == 3 && v(*c).iter().all(|p| part(p)));
    let clock = t.split_once(':').is_some_and(|(h, m)| part(h) && part(m.split_whitespace().next().unwrap_or("")) && matches!(m.split_whitespace().nth(1), None | Some("am" | "pm")));
    (day || clock).then(|| Expr::str(t))
}
/// `1010 + 11`, where every number could be binary and one is long enough that it probably is.
pub fn binary_formula(t: &str) -> Option<Expr> {
    let t = &t.trim().replace(" plus ", " + ").replace(" minus ", " - ").replace(" times ", " * ");
    let ok = t.chars().all(|c| matches!(c, '0' | '1' | ' ' | '+' | '-' | '*')) && t.contains(['+', '-', '*']);
    let v: Vec<&str> = t.split(['+', '-', '*']).map(str::trim).collect();
    (ok && v.iter().all(|p| !p.is_empty() && !p.contains(' ')) && v.iter().any(|p| p.len() > 1)).then(|| Expr::str(t))
}
