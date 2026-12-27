//! Numbers written in other ways, digits, bases, divisors, comparisons and sequences.
use crate::Brain;
use crate::found::*;
use crate::page::*;
use crate::words::*;
use quod_area::unit;
use quod_check as check;
use quod_engine::arith::{div, i, mul};
use quod_engine::{numeric, units};
use quod_expr::Expr;
use quod_num::{prime, Int, Rat};

const AREA: &str = "numbers";
fn int(n: i64) -> Int {
    Int::from(n)
}
pub fn rational(t: &str) -> Option<Rat> {
    // "1,234" is one number; "1,2" and "(4,6)" are two and never 12 or 46
    let b = t.trim().as_bytes();
    let digits = |k: usize| b[k + 1..].iter().take_while(|c| c.is_ascii_digit()).count();
    if (0..b.len()).any(|k| b[k] == b',' && (k == 0 || !b[k - 1].is_ascii_digit() || digits(k) != 3)) {
        return None;
    }
    let t = t.trim().replace(',', "");
    Rat::parse(&t).or_else(|| quod_engine::arith::canon(&undecimal(&constant(&t)?)).as_rat())
}
fn natural_number(t: &str) -> Option<Int> {
    let t = t.trim();
    let grouped = t.contains(',') && t.split(',').enumerate().all(|(k, p)| p.chars().all(|c| c.is_ascii_digit()) && if k == 0 { (1..=3).contains(&p.len()) } else { p.len() == 3 });
    let r = if grouped { Rat::parse(&t.replace(',', ""))? } else { rational(t)? };
    (r.is_int() && !r.is_neg()).then(|| r.num().clone())
}
fn small(t: &str, most: u64) -> Option<u64> {
    natural_number(t)?.to_u64().filter(|n| *n <= most)
}
/// 10th, tenth, 10
fn position(t: &str, most: u64) -> Option<u64> {
    const NAMES: [&str; 12] = ["first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth", "eleventh", "twelfth"];
    let t = t.trim().to_lowercase();
    if let Some(k) = NAMES.iter().position(|n| *n == t) {
        return Some(k as u64 + 1);
    }
    small(t.trim_end_matches(|c: char| c.is_alphabetic()), most).filter(|_| ["st", "nd", "rd", "th"].iter().any(|s| t.ends_with(s)) || t.chars().all(|c| c.is_ascii_digit()))
}
fn words_answer(read: String, title: &str, line: impl Into<Piece>, reason: &str) -> Found {
    Found::new(AREA, read).answer(title, vec![line.into()], Grade::EXACT, reason)
}
fn number_answer(read: String, title: &str, n: &Expr, reason: &str) -> Found {
    Found::exact(AREA, read, title, n, reason)
}

// ---------- ways of writing ----------
/// Does the decimal expansion end?
pub fn finite(r: &Rat) -> bool {
    let mut d = r.den().clone();
    for p in [2, 5] {
        loop {
            let (q, rest) = d.divrem(&int(p));
            if !rest.is_zero() {
                break;
            }
            d = q;
        }
    }
    d.is_one()
}
/// A finite decimal in full: 0.375
pub fn plain(r: &Rat) -> String {
    let mut k = 0;
    let mut v = r.abs();
    while !v.is_int() && k < 400 {
        v = v * Rat::from(10);
        k += 1;
    }
    let t = v.num().to_string();
    let t = if t.len() <= k { format!("{}{t}", "0".repeat(k + 1 - t.len())) } else { t };
    let (a, b) = t.split_at(t.len() - k);
    format!("{}{a}{}{b}", if r.is_neg() { "-" } else { "" }, if k > 0 { "." } else { "" })
}
/// 0.1(6) for 1/6: the digits in brackets repeat for ever.
pub fn repeating(r: &Rat) -> Option<String> {
    if finite(r) {
        return Some(plain(r));
    }
    let d = r.den().to_i64().filter(|d| *d < 1_000_000)?;
    let (q, rest) = r.abs().num().divrem(r.den());
    let mut rest = rest.to_i64()?;
    let mut seen = std::collections::HashMap::new();
    let mut digits = String::new();
    while !seen.contains_key(&rest) {
        if digits.len() > 60 {
            return None;
        }
        seen.insert(rest, digits.len());
        rest *= 10;
        digits.push(char::from(b'0' + (rest / d) as u8));
        rest %= d;
    }
    let (a, b) = digits.split_at(seen[&rest]);
    Some(format!("{}{q}.{a}({b})", if r.is_neg() { "-" } else { "" }))
}
/// To so many significant digits: 1.23 × 10^5
pub fn scientific(r: &Rat, most: usize) -> String {
    if r.is_zero() {
        return "0".into();
    }
    let mut k = 0i64;
    let mut v = r.abs();
    let ten = Rat::from(10);
    // Close from the number of digits, then exact
    let guess = v.num().to_string().len() as i64 - v.den().to_string().len() as i64;
    v = v * ten.pow(-guess);
    k += guess;
    while v >= ten {
        v = v / &ten;
        k += 1;
    }
    while v < Rat::one() {
        v = v * &ten;
        k -= 1;
    }
    let mut m = round_to(&v, most as i64 - 1);
    if m >= ten {
        m = m / &ten;
        k += 1;
    }
    format!("{}{} × 10^{k}", if r.is_neg() { "-" } else { "" }, plain(&m))
}
/// Halves are rounded away from zero, as schools do.
pub fn round_to(r: &Rat, places: i64) -> Rat {
    let p = Rat::from(10).pow(places);
    let v = (r.abs() * &p + Rat::frac(1, 2)).floor();
    let v = Rat::from(v) / p;
    if r.is_neg() { -v } else { v }
}
fn in_base(n: &Int, b: u32) -> String {
    let mut n = n.clone();
    let mut out = vec![];
    while !n.is_zero() {
        let (q, r) = n.divrem(&int(b as i64));
        out.push(char::from_digit(r.to_i64().unwrap_or(0) as u32, b).unwrap_or('?').to_ascii_uppercase());
        n = q;
    }
    if out.is_empty() { "0".into() } else { out.iter().rev().collect() }
}
fn from_base(t: &str, b: u32) -> Option<Int> {
    let t = t.trim().replace([' ', '_'], "").to_lowercase();
    let t = match b {
        2 => t.strip_prefix("0b"),
        8 => t.strip_prefix("0o"),
        16 => t.strip_prefix("0x").or(t.strip_prefix('#')),
        _ => None,
    }.unwrap_or(&t);
    if t.is_empty() || t.len() > 5000 {
        return None;
    }
    t.chars().try_fold(int(0), |n, c| Some(n * int(b as i64) + int(c.to_digit(b)? as i64)))
}
fn base(t: &str) -> Option<u32> {
    Some(match t.trim().to_lowercase().as_str() {
        "binary" => 2,
        "ternary" => 3,
        "octal" => 8,
        "decimal" | "denary" => 10,
        "hex" | "hexadecimal" => 16,
        t => t.strip_prefix("base ")?.trim().parse().ok().filter(|b| (2..=36).contains(b))?,
    })
}
fn base_name(b: u32) -> String {
    match b {
        2 => "binary".into(),
        8 => "octal".into(),
        10 => "decimal".into(),
        16 => "hexadecimal".into(),
        b => format!("base {b}"),
    }
}
pub fn bases(t: &str) -> Option<Found> {
    let make = |n: Int, from: u32, to: u32, src: &str| {
        let out = in_base(&n, to);
        let mut p = words_answer(format!("{src} ({}) in {}", base_name(from), base_name(to)), "Number base", out, "Exact whole-number arithmetic");
        p.answer.as_mut().unwrap().value = Some(Expr::int(n.clone()));
        if to != 10 {
            // Divide again and again; the remainders are the digits
            let mut rows = vec![];
            let mut v = n.clone();
            while !v.is_zero() && rows.len() < 40 {
                let (q, r) = v.divrem(&int(to as i64));
                rows.push(vec![format!("{v} / {to}"), q.to_string(), in_base(&r, to)]);
                v = q;
            }
            p = p.table("Divide again and again, then read the remainders from the bottom up", &["division", "quotient", "remainder"], rows);
        } else {
            let lo = src.trim().to_lowercase();
            let plain = match from { 2 => lo.strip_prefix("0b"), 8 => lo.strip_prefix("0o"), 16 => lo.strip_prefix("0x"), _ => None }.unwrap_or(&lo);
            let d: Vec<char> = plain.chars().filter(|c| c.is_alphanumeric()).collect();
            if d.len() <= 20 {
                let sum = d.iter().enumerate().filter(|(_, c)| **c != '0').map(|(k, c)| format!("{}*{from}^{}", c.to_digit(36).unwrap_or(0), d.len() - 1 - k)).collect::<Vec<_>>().join(" + ");
                p = p.steps(vec![Step::new("Each digit counts a power of the base", format!("{sum} = {n}"))]);
            }
        }
        p.rows("forms", "In other bases", [2, 8, 10, 16].iter().filter(|b| **b != to && **b != from).map(|b| Row::new(base_name(*b), in_base(&n, *b), Grade::EXACT)).collect())
    };
    let both = ["(convert) * from * to *", "(convert) * (in) * to *", "(what is) * in * (in|as) *"];
    if let Some(f) = try_fit(t, &both, |c| {
        let (b, to) = (base(c[1])?, base(c[2])?);
        Some(make(from_base(c[0], b)?, b, to, c[0]))
    }) {
        return Some(f);
    }
    if let Some(f) = try_fit(t, &["(convert) (the) binary|hex|hexadecimal|octal (number) * to|in|as|into *"], |c| {
        let w = t.to_lowercase();
        let b = ["binary", "hexadecimal", "hex", "octal"].iter().find(|b| w.split(' ').any(|x| x == **b))?;
        let to = base(c[1])?;
        Some(make(from_base(c[0], base(b)?)?, base(b)?, to, c[0]))
    }) {
        return Some(f);
    }
    try_fit(t, &["(convert|write|what) (is) * to|in|as|into (a) * (number|notation|form)"], |c| {
        let to = base(c[1])?;
        let lo = c[0].to_lowercase();
        if let Some(b) = if lo.starts_with("0x") { Some(16) } else if lo.starts_with("0b") { Some(2) } else if lo.starts_with("0o") { Some(8) } else { None } {
            return Some(make(from_base(&lo, b)?, b, to, c[0]));
        }
        // 1011 base 2 in decimal
        if let Some((a, b)) = lo.split_once(" base ") {
            let b: u32 = b.trim().parse().ok().filter(|b| (2..=36).contains(b))?;
            return Some(make(from_base(a, b)?, b, to, a));
        }
        if to == 10 {
            // Nobody asks for the decimal form of a decimal number
            if lo.len() > 3 && lo.bytes().all(|b| b == b'0' || b == b'1') {
                return Some(make(from_base(&lo, 2)?, 2, 10, c[0]).as_usual("Read as binary, because it has only the digits 0 and 1"));
            }
            // "1/7 in decimal" is a question about fractions; letters can only be hexadecimal
            return if lo.chars().all(|c| c.is_ascii_hexdigit()) && lo.chars().any(|c| c.is_ascii_alphabetic()) { Some(make(from_base(&lo, 16)?, 16, 10, c[0]).as_usual("Read as hexadecimal because of the letters")) } else { None };
        }
        Some(make(natural_number(c[0])?, 10, to, c[0]))
    })
}
const ROMAN: [(i64, &str); 13] = [(1000, "M"), (900, "CM"), (500, "D"), (400, "CD"), (100, "C"), (90, "XC"), (50, "L"), (40, "XL"), (10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")];
fn to_roman(mut n: i64) -> String {
    let mut out = String::new();
    for (v, t) in ROMAN {
        while n >= v {
            out += t;
            n -= v;
        }
    }
    out
}
fn from_roman(t: &str) -> Option<i64> {
    let mut rest = t.trim();
    let mut n = 0;
    for (v, w) in ROMAN {
        while let Some(r) = rest.strip_prefix(w) {
            rest = r;
            n += v;
        }
    }
    // Only the standard spelling: IIII and IC are not
    (rest.is_empty() && n > 0 && to_roman(n) == t.trim()).then_some(n)
}
fn roman(t: &str) -> Option<Result<Found, String>> {
    // XIV + VI: at least one numeral has to be longer than a letter, which could be an unknown
    let w: Vec<&str> = t.split(' ').collect();
    if w.len() >= 3 && w.len() % 2 == 1 && w.iter().skip(1).step_by(2).all(|o| matches!(*o, "+" | "-" | "*" | "/" | "times" | "plus" | "minus")) && w.iter().any(|w| w.len() > 1 && from_roman(w).is_some()) {
        let v: Option<Vec<i64>> = w.iter().step_by(2).map(|n| if n.chars().all(|c| c.is_ascii_uppercase()) { from_roman(n) } else { None }).collect();
        if let Some(v) = v {
            let mut s = v[0].to_string();
            for (o, n) in w.iter().skip(1).step_by(2).zip(&v[1..]) {
                s += &format!(" {} {n}", match *o { "times" => "*", "plus" => "+", "minus" => "-", o => o });
            }
            let r = neat(&constant(&s)?);
            let numeral = r.as_i64().filter(|n| (1..4000).contains(n)).map(to_roman);
            let f = number_answer(s, "Result", &r, "The Roman numerals were read as numbers");
            return Some(Ok(match numeral { Some(n) => f.note(format!("In Roman numerals: {n}")), None => f }));
        }
    }
    let parts = |n: i64| {
        let mut rest = n;
        let mut out = vec![];
        for (v, w) in ROMAN {
            let k = rest / v;
            if k > 0 {
                out.push(format!("{} = {}", w.repeat(k as usize), v * k));
                rest %= v;
            }
        }
        out.join(", ")
    };
    if let Some(r) = try_fit(t, &["(convert|write|what) (is) * in|to|as|into (a) roman numerals|numeral", "roman numerals|numeral for|of *"], |c| {
        let n = natural_number(c[0])?.to_i64()?;
        if !(1..=3999).contains(&n) {
            return Some(Err("Roman numerals in their usual form run from 1 to 3999".to_string()));
        }
        Some(Ok(words_answer(format!("{n} in Roman numerals"), "Roman numerals", to_roman(n), "Built from the standard seven letters, largest first").note(parts(n))))
    }) {
        return Some(r);
    }
    try_fit(t, &["(convert|what) (is) (the) roman numeral|numerals *", "(convert|what) (is|number) (is) * in|to|as (a) numbers|number|decimal|digits|arabic", "(convert) * from roman numerals", "* in|as (an) arabic|ordinary numerals|numbers"], |c| {
        let n = from_roman(c[0])?;
        Some(Ok(number_answer(format!("the Roman numeral {}", c[0]), "Number", &i(n), "Each letter has a fixed value; a smaller one before a larger one is subtracted").note(parts(n))))
    })
}
fn forms(t: &str) -> Option<Found> {
    let dots = t.contains("...") || t.contains('…') || t.contains('(') && t.contains('.');
    let as_fraction = ["(write|convert|express|what|turn) (is) * as|to|into|in (a) (simplified) fraction (in) (simplest|lowest) (form|terms)", "(write|convert|express|what) (is) * in fraction form"];
    if let Some(f) = try_fit(t, &as_fraction, |c| {
        let (r, note) = match repeating_value(c[0]).filter(|_| dots) {
            Some(r) => (r, true),
            // 0.45... does not say which digits go on
            None if c[0].contains("...") || c[0].contains('…') => return None,
            None => (percent_or_number(c[0])?, false),
        };
        let mut p = number_answer(format!("{} as a fraction", c[0]), "Fraction", &Expr::rat(r.clone()), if note { "The repeating digits are a geometric series with an exact sum" } else { "Exact arithmetic" });
        if note {
            p = p.as_usual("The last digits are taken to repeat for ever");
        } else if finite(&r) && !r.is_int() {
            let mut k = 0;
            while !(&r * &Rat::from(10).pow(k)).is_int() {
                k += 1;
            }
            let (n, d) = ((&r * &Rat::from(10).pow(k)).num().clone(), Int::from(10u64).pow(k as u64));
            let g = n.gcd(&d);
            p = p.steps(vec![Step::new(format!("Write the {k} decimal place{} over {d}", if k == 1 { "" } else { "s" }), format!("{n}/{d}")), Step::new(format!("Divide both by {g}"), &Expr::rat(r.clone()))]);
        }
        Some(mixed_row(p, &r))
    }) {
        return Some(f);
    }
    if let Some(f) = try_fit(t, &["(write|convert|express|what|turn) (is) * as|to|into|in (a) decimal (number|form)"], |c| {
        let r = percent_or_number(c[0]).filter(|_| !c[0].contains("...")).or_else(|| if dots { repeating_value(c[0]) } else { None })?;
        if r.is_int() && !c[0].contains(['%', '/', '.']) {
            return None;
        }
        let line = repeating(&r)?;
        let rep = line.contains('(');
        let p = words_answer(format!("{} as a decimal", c[0]), "Decimal", line, if rep { "Long division: once a remainder comes back, the digits repeat" } else { "Exact: the division ends" });
        Some(if rep { p.as_usual("The digits in brackets repeat for ever") } else { p }.value(&Expr::rat(r)))
    }) {
        return Some(f);
    }
    if let Some(f) = try_fit(t, &["(write|convert|express|what|turn) (is) * as|to|into|in (a) percentage|percent|%"], |c| {
        let r = rational(c[0])? * Rat::from(100);
        let line = if finite(&r) { format!("{}%", plain(&r)) } else { format!("{r}%") };
        Some(words_answer(format!("{} as a percentage", c[0]), "Percentage", line, "Exact: percent means one hundredth, so multiply by 100").steps(vec![Step::new("Multiply by 100", format!("{} * 100 = {}", c[0], if finite(&r) { plain(&r) } else { format!("{r} ≈ {}", short(&Expr::rat(r.clone()), 6)) }))]).value(&Expr::rat(r)))
    }) {
        return Some(f);
    }
    if let Some(f) = try_fit(t, &["(write|convert|express|what|turn) (is) * as|to|into (a) mixed number|fraction|numeral"], |c| {
        let r = rational(c[0])?;
        let (q, rest) = r.abs().num().divrem(r.den());
        if q.is_zero() || rest.is_zero() {
            return Some(words_answer(format!("{} as a mixed number", c[0]), "Mixed number", r.to_string(), if rest.is_zero() { "It is a whole number" } else { "It is less than one, so it has no whole part" }));
        }
        let sign = if r.is_neg() { "-" } else { "" };
        Some(words_answer(format!("{} as a mixed number", c[0]), "Mixed number", format!("{sign}{q} {rest}/{}", r.den()), "Exact: divide with remainder").steps(vec![Step::new(format!("{} divided by {} is {q} with remainder {rest}", r.abs().num(), r.den()), format!("{} = {q}*{} + {rest}", r.abs().num(), r.den()))]).value(&Expr::rat(r)))
    }) {
        return Some(f);
    }
    if let Some(f) = try_fit(t, &["(write|convert|express|what|turn) (is) * as|to|into (an) improper fraction"], |c| {
        let r = rational(c[0])?;
        Some(number_answer(format!("{} as an improper fraction", c[0]), "Improper fraction", &Expr::rat(r), "Exact arithmetic"))
    }) {
        return Some(f);
    }
    try_fit(t, &["(write|convert|express|what) (is) * in|to|into|as|using (a) scientific|standard notation|form|index-form", "scientific|standard notation|form of|for *"], |c| {
        let v = rational(c[0])?;
        let k = v.num().to_string().trim_end_matches('0').len().max(1);
        if !finite(&v) {
            return None;
        }
        let digits = plain(&v).trim_start_matches(['-', '0', '.']).replace('.', "").trim_end_matches('0').len().max(1);
        Some(words_answer(format!("{} in scientific notation", c[0]), "Scientific notation", scientific(&v, digits.max(k)), "Exact: a number from 1 up to 10, times a power of ten").value(&Expr::rat(v)))
    })
}
fn mixed_row(p: Found, r: &Rat) -> Found {
    let (q, rest) = r.abs().num().divrem(r.den());
    if q.is_zero() || rest.is_zero() {
        return p;
    }
    p.rows("forms", "Other forms", vec![Row::new("Mixed number", format!("{}{q} {rest}/{}", if r.is_neg() { "-" } else { "" }, r.den()), Grade::EXACT)])
}
fn percent_or_number(t: &str) -> Option<Rat> {
    match t.trim().strip_suffix('%').or(t.trim().strip_suffix(" percent")) {
        Some(p) => Some(rational(p)? / Rat::from(100)),
        None => rational(t),
    }
}
/// 0.333..., 0.(3), 0.1666..., 0.142857142857...
fn repeating_value(t: &str) -> Option<Rat> {
    let t = t.trim().replace('…', "...");
    let (fixed, block) = if let Some((a, b)) = t.trim_end_matches('.').split_once('(') {
        (a.to_string(), b.strip_suffix(')')?.to_string())
    } else {
        let d = t.strip_suffix("...")?;
        let (_, frac) = d.split_once('.')?;
        // The shortest block that is seen at least twice at the end (three times for one digit)
        let n = frac.len();
        let k = (1..=n / 2).find(|k| {
            let b = &frac[n - k..];
            frac[..n - k].ends_with(b) && (*k > 1 || n < 3 || frac[..n - 1].ends_with(&b.repeat(1)))
        })?;
        let b = &frac[n - k..];
        let mut head = &d[..d.len() - k];
        while head.ends_with(b) {
            head = &head[..head.len() - k];
        }
        (head.to_string(), b.to_string())
    };
    if block.is_empty() || !block.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let places = fixed.split_once('.')?.1.len() as i64;
    let neg = fixed.starts_with('-');
    let head = Rat::parse(&if fixed.ends_with('.') { format!("{fixed}0") } else { fixed })?.abs();
    let tail = Rat::from(Int::parse(&block)?) / (Rat::from(10).pow(block.len() as i64) - Rat::one()) / Rat::from(10).pow(places);
    let v = head + tail;
    Some(if neg { -v } else { v })
}
/// Numbers with a name of their own, and roots with a number: 4th root of 81
fn named(t: &str) -> Option<Found> {
    if !fits(t, "(what) (is) (the) (value) (of) (the) golden ratio|number|mean").is_empty() || !fits(t, "(what) (is) (the) (value) (of) (the) golden ratio").is_empty() {
        let v = neat(&constant("(1+sqrt(5))/2")?);
        return Some(Found::exact(AREA, "the golden ratio", "Golden ratio", &v, "The positive solution of x^2 = x + 1").note("A line is cut in this ratio when the whole is to the longer part as the longer part is to the shorter."));
    }
    try_fit(t, &["(what|find) (is) (the) * root of *"], |c| {
        let n = position(c[0], 1000).filter(|n| *n > 1 && !c[0].chars().all(|c| c.is_ascii_digit()))?;
        let v = rational(c[1])?;
        // An odd root of a negative number is the negative real one
        if v.is_neg() && n % 2 == 0 {
            return None;
        }
        let root = neat(&Expr::call("Power", vec![Expr::rat(v.abs()), Expr::rat(Rat::frac(1, n as i64))]));
        let root = if v.is_neg() { neat(&quod_engine::arith::neg(&root)) } else { root };
        check::prove_equal(&Expr::call("Power", vec![root.clone(), i(n as i64)]), &Expr::rat(v.clone())).then(|| Found::exact(AREA, format!("{} root of {}", c[0], c[1]), "Root", &root, &format!("Its power with exponent {n} is {}", c[1])))
    })
}
fn rounding(t: &str) -> Option<Found> {
    let say = |what: &str, r: Rat, how: &str, places: i64| {
        let mut line = plain(&r);
        // 2.50 to two places keeps its zero
        if places > 0 {
            if !line.contains('.') {
                line.push('.');
            }
            while line.split_once('.').is_some_and(|p| (p.1.len() as i64) < places) {
                line.push('0');
            }
        }
        words_answer(format!("{what} rounded to {how}"), "Rounded", line, "Exact rounding; a half is rounded away from zero").value(&Expr::rat(r))
    };
    let number = |t: &str| -> Option<Rat> {
        // "round pi" on its own would be 3, which is not the number that was meant
        if has_word(t, &["round", "rounded", "write", "give"]) {
            return None;
        }
        rational(t).or_else(|| {
            // pi to 3 places: enough digits to be sure of the rounding
            let e = constant(t)?;
            undecimal(&numeric::digits(&e, 30)?).as_rat()
        })
    };
    let count = |t: &str| small(t, 200).or_else(|| ["one", "two", "three", "four", "five", "six"].iter().position(|n| *n == t.trim()).map(|k| k as u64 + 1)).map(|n| n as i64);
    if let Some(f) = try_fit(t, &["(round|write|give) * (rounded) (off) to|correct-to * decimal|d.p|dp (places|place|points)", "(round|write|give) * (rounded) (off) to * decimals|dp"], |c| {
        let (v, n) = (number(c[0])?, count(c[1])?);
        Some(say(c[0], round_to(&v, n), &format!("{n} decimal place{}", if n == 1 { "" } else { "s" }), n))
    }) {
        return Some(f);
    }
    if let Some(f) = try_fit(t, &["(round|write|give) * (rounded) (off) to|correct-to * significant|sig|s.f|sf (figures|digits|figs|figure|digit|fig)", "(round|write|give) * (rounded) (off) to * sf"], |c| {
        let (v, n) = (number(c[0])?, count(c[1]).filter(|n| *n > 0)?);
        if v.is_zero() {
            return None;
        }
        let mut k = 0i64;
        while v.abs() * Rat::from(10).pow(k) >= Rat::from(1) {
            k -= 1;
        }
        while v.abs() * Rat::from(10).pow(k) < Rat::from(1) {
            k += 1;
        }
        // v 10^k is now in [1, 10)
        Some(say(c[0], round_to(&v, n - 1 + k), &format!("{n} significant figure{}", if n == 1 { "" } else { "s" }), n - 1 + k))
    }) {
        return Some(f);
    }
    try_fit(t, &["round * (off) to (the) (nearest) *", "* rounded (off) to (the) (nearest) *", "* to the nearest *"], |c| {
        let v = number(c[0])?;
        let w = c[1].to_lowercase();
        let (w, places) = match w.trim_end_matches('s') {
            "whole number" | "integer" | "whole" | "one" | "unit" | "1" => ("whole number", 0),
            "ten" | "10" => ("ten", -1),
            "hundred" | "100" => ("hundred", -2),
            "thousand" | "1000" | "1,000" => ("thousand", -3),
            "ten thousand" | "10000" | "10,000" => ("ten thousand", -4),
            "hundred thousand" => ("hundred thousand", -5),
            "million" => ("million", -6),
            "tenth" | "0.1" => ("tenth", 1),
            "hundredth" | "0.01" | "cent" => ("hundredth", 2),
            "thousandth" | "0.001" => ("thousandth", 3),
            _ => return None,
        };
        Some(say(c[0], round_to(&v, places), &format!("the nearest {w}"), places))
    })
}
const SMALL: [&str; 20] = ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen"];
const TENS: [&str; 10] = ["", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];
fn spelled(n: i64) -> String {
    let below = |n: i64| -> String {
        let mut o = vec![];
        if n >= 100 {
            o.push(format!("{} hundred", SMALL[(n / 100) as usize]));
        }
        let r = n % 100;
        if r > 0 {
            let w = if r < 20 { SMALL[r as usize].to_string() } else { [TENS[(r / 10) as usize], SMALL[(r % 10) as usize]][..if r % 10 == 0 { 1 } else { 2 }].join("-") };
            o.push(if n > 100 { format!("and {w}") } else { w });
        }
        o.join(" ")
    };
    if n == 0 {
        return "zero".into();
    }
    let mut out = vec![];
    for (v, w) in [(1_000_000_000_000, "trillion"), (1_000_000_000, "billion"), (1_000_000, "million"), (1000, "thousand")] {
        if n / v % 1000 > 0 {
            out.push(format!("{} {w}", below(n / v % 1000)));
        }
    }
    if n % 1000 > 0 {
        let w = below(n % 1000);
        out.push(if n > 1000 && n % 1000 < 100 { format!("and {w}") } else { w });
    }
    out.join(" ")
}

// ---------- digits ----------
fn digits(t: &str, brain: &mut dyn Brain) -> Option<Result<Found, String>> {
    let mut value = |t: &str| -> Option<Result<Int, String>> {
        let e = constant(t)?;
        Some(match brain.run(&e) {
            Ok(v) => match v.as_int() {
                Some(n) if !n.is_neg() => Ok(n.clone()),
                _ => return None,
            },
            Err(m) => Err(m),
        })
    };
    if let Some(r) = try_fit(t, &["(what|find) (is) (the) number of digits of|in *", "how many digits does|do|are|is * have", "how many digits (are) (there) in|of *", "digit count of *", "how many digits has *"], |c| {
        Some(value(c[0])?.map(|n| {
            let t = n.to_string();
            let p = number_answer(format!("number of digits of {}", c[0]), "Number of digits", &i(t.len() as i64), "The number was worked out in full and its digits counted");
            if t.len() > 12 { p.rows("forms", "The number", vec![Row::new("Begins", t[..12].to_string(), Grade::EXACT), Row::new("Ends", t[t.len() - 12..].to_string(), Grade::EXACT)]) } else { p.note(format!("The number is {t}.")) }
        }))
    }) {
        return Some(r);
    }
    if let Some(r) = try_fit(t, &["(what|find) (is) (the) sum of (the) digits of|in *", "digit|digital sum of *", "add (the) digits of *"], |c| {
        Some(value(c[0])?.map(|n| {
            let t = n.to_string();
            let s: i64 = t.bytes().map(|b| (b - b'0') as i64).sum();
            let p = number_answer(format!("sum of the digits of {}", c[0]), "Sum of digits", &i(s), "The digits were added one by one");
            if t.len() <= 20 { p.steps(vec![Step::new("Add the digits", format!("{} = {s}", t.chars().map(String::from).collect::<Vec<_>>().join(" + ")))]) } else { p }
        }))
    }) {
        return Some(r);
    }
    if let Some(r) = try_fit(t, &["(find) (the) (number) (of) (trailing) zeros|zeroes (at) (the) (end) (of) (in) *", "how many (trailing) zeros|zeroes (are) (there) (at|on) (the) (end) (of) (in) (does) * (end) (have|with)"], |c| {
        let n = has_word(t, &["trailing", "end"]).then(|| constant(c[0])).flatten()?;
        let n = n.args_of("Factorial")?[0].as_int()?.to_u64()?;
        let (mut p, mut rows, mut all) = (5u64, vec![], 0);
        while p <= n {
            rows.push(vec![format!("multiples of {p} up to {n}"), (n / p).to_string()]);
            all += n / p;
            let Some(q) = p.checked_mul(5) else { break };
            p = q;
        }
        Some(Ok(number_answer(format!("zeros at the end of {n}!"), "Zeros at the end", &Expr::int(Int::from(all)), "Every zero needs a factor 5, and there are always enough factors 2. So the factors 5 were counted").table("Factors 5", &["counted", "how many"], rows)))
    }) {
        return Some(r);
    }
    // The last digits come from the remainder, without the whole number
    try_fit(t, &["(what|find) (is|are) (the) last|final digit of|in *", "(what|find) (is) (the) units|ones|unit digit of|in *", "(what|find) (is|are) (the) last|final * digits of|in *"], |c| {
        let (k, n) = match c {
            [n] => (1, *n),
            [k, n] => (small(k, 50).or_else(|| SMALL.iter().position(|w| w == k).map(|k| k as u64)).filter(|k| *k > 0)?, *n),
            _ => return None,
        };
        let e = constant(n)?;
        let m = Int::from(10u64).pow(k);
        let r = match e.args_of("Power") {
            Some([b, x]) if b.as_int().is_some_and(|b| !b.is_neg()) && x.as_int().is_some_and(|x| !x.is_neg()) => b.as_int()?.modpow(x.as_int()?, &m),
            _ => match value(n)? {
                Ok(v) => v.divrem(&m).1,
                Err(m) => return Some(Err(m)),
            },
        };
        let text = format!("{}{r}", "0".repeat((k as usize).saturating_sub(r.to_string().len())));
        Some(Ok(words_answer(format!("last {k} digit{} of {n}", if k == 1 { "" } else { "s" }), "Last digits", text, "This is the remainder after division by a power of ten, worked out exactly").value(&Expr::int(r))))
    })
}

/// If 3 apples cost 2.40, how much do 5 cost?
fn in_proportion(t: &str) -> Option<Found> {
    try_fit(t, &["if|when * cost|costs|weigh|weighs|take|takes|need|needs|use|uses|make|makes * (then) (what|how) (much|many) (is|are|do|does|will|would) (the) (cost|price|weight) (of|for) * (cost|weigh|take|need|use|make)", "* cost|costs|weigh|weighs|need|needs|use|uses|make|makes * (then) what|how (much|many) (is|are|do|does|will|would) (the) (cost|price|weight) (of|for) * (cost|weigh|need|use|make)"], |c| {
        // More people take less time, so times are left alone
        if has_word(t, &["take", "takes", "workers", "people", "men", "hours", "days", "minutes"]) {
            return None;
        }
        let count = |t: &str| -> Option<(Expr, String)> {
            let (n, what) = t.split_once(' ').unwrap_or((t, ""));
            Some((undecimal(&constant(n)?), what.trim().to_lowercase()))
        };
        // "4 apples cost 2 euros, how much do 6 pears cost" comes round again with its words in another order. A verb inside a piece
        // says that two things are spoken of
        if c.iter().any(|x| has_word(x, &["cost", "costs", "need", "needs", "weigh", "weighs", "use", "uses", "make", "makes"])) {
            return None;
        }
        let ((a, what), (b, other)) = (count(c[0])?, count(c[2])?);
        let same = |a: &str, b: &str| a.trim_end_matches('s') == b.trim_end_matches('s');
        if what.is_empty() || !other.is_empty() && !same(&what, &other) || !is_positive(&a) || !is_positive(&b) {
            return None;
        }
        // 2.40, €2.40 or 250 g
        let p = c[1].trim();
        let sign = p.chars().next().filter(|c| matches!(c, '$' | '€' | '£'));
        let p = p.trim_start_matches(['$', '€', '£']);
        let (n, unit) = p.split_once(' ').unwrap_or((p, ""));
        let price = undecimal(&constant(n)?);
        let one = neat(&div(&price, &a));
        let all = neat(&mul(&one, &b));
        let money = has_word(t, &["cost", "costs"]);
        let show = |v: &Expr| -> String {
            let n = match v.as_rat() {
                Some(r) if money && (&r * &Rat::from(100)).is_int() => format!("{:.2}", r.to_f64()),
                _ => short(v, 8),
            };
            format!("{}{n}{}", sign.map_or(String::new(), String::from), if unit.is_empty() { String::new() } else { format!(" {unit}") })
        };
        let p = words_answer(format!("{} for {a} {what}, so how much for {b}", show(&price)), if money { "Cost" } else { "Amount" }, show(&all), "Divided by the first number and multiplied by the second").value(&all);
        Some(p.as_usual("The amount grows in proportion to the number").steps(vec![Step::new("For one", show(&one)), Step::new(format!("For {b}"), format!("{b} * {} = {}", show(&one), show(&all)))]))
    })
}
/// 7:45 + 1:30
fn clock_sum(t: &str) -> Option<Found> {
    let u = t.replace(" plus ", " + ").replace(" minus ", " - ").replace(" - ", " + -").replace(' ', "");
    let v: Vec<(i64, u64)> = u.split('+').map(|p| {
        let (sign, p) = p.strip_prefix('-').map_or((1, p), |p| (-1, p));
        let (h, m) = p.split_once(':')?;
        let ok = |t: &str, n: std::ops::RangeInclusive<usize>| n.contains(&t.len()) && t.chars().all(|c| c.is_ascii_digit());
        let m = ok(h, 1..=4).then_some(()).and(ok(m, 2..=2).then(|| m.parse::<u64>().ok()).flatten()).filter(|m| *m < 60)?;
        Some((sign, h.parse::<u64>().ok()? * 60 + m))
    }).collect::<Option<_>>()?;
    if v.len() < 2 {
        return None;
    }
    let all: i64 = v.iter().map(|(s, m)| s * *m as i64).sum();
    let (sign, n) = (if all < 0 { "-" } else { "" }, all.unsigned_abs());
    let many = |n: u64, w: &str| format!("{n} {w}{}", if n == 1 { "" } else { "s" });
    let p = words_answer(t.to_string(), "Time", format!("{sign}{}:{:02}", n / 60, n % 60), "Hours and minutes were added with 60 minutes to the hour");
    Some(p.as_usual("The numbers are read as hours and minutes").rows("forms", "Other forms", vec![Row::new("In words", format!("{sign}{} {}", many(n / 60, "hour"), many(n % 60, "minute")), Grade::EXACT), Row::new("In minutes", all.to_string(), Grade::EXACT)]))
}
/// The sum of some dice: every total with its chance.
fn dice(t: &str) -> Option<Found> {
    let n = try_fit(t, &["(roll|throw|rolling|throwing) * (six-sided|fair) dice|die", "(roll|throw) (a) (fair) dice|die", "(probability) distribution|probabilities of|for (the) (sum) (of) (rolling) * (fair) dice"], |c| match c {
        [n] => small(n, 12).or_else(|| SMALL.iter().position(|w| w == n).map(|k| k as u64)),
        _ => Some(1),
    }).filter(|n| (1..=12).contains(n))?;
    // ways[k] is the number of ways to throw k with the dice so far
    let mut ways = vec![Int::from(1u64)];
    for _ in 0..n {
        let mut next = vec![Int::from(0u64); ways.len() + 6];
        for (k, w) in ways.iter().enumerate() {
            (1..=6).for_each(|d| next[k + d] = &next[k + d] + w);
        }
        ways = next;
    }
    let all = Int::from(6u64).pow(n);
    let rows: Vec<(usize, Rat)> = ways.iter().enumerate().skip(n as usize).map(|(k, w)| (k, Rat::new(w.clone(), all.clone()))).collect();
    let mean = Rat::frac(7 * n as i64, 2);
    let line = if n == 1 { "Each of the six faces has the chance 1/6".to_string() } else { format!("Totals from {n} to {}, with the mean {mean}", 6 * n) };
    let p = Found::new("chance", if n == 1 { "one throw of a fair die".into() } else { format!("the total of {n} fair dice") }).answer("Chances", vec![line.into()], Grade::EXACT, "All throws are equally likely and were counted");
    let p = p.card("distribution", "Distribution", Body::Bars(rows.iter().map(|(k, r)| (k.to_string(), r.to_f64(), false)).collect()));
    let p = p.table("Chance of every total", &["total", "chance", "decimal"], rows.iter().map(|(k, r)| vec![k.to_string(), r.to_string(), short(&Expr::rat(r.clone()), 6)]).collect());
    Some(p.note("Quod works out chances. It does not throw dice for you, because a page always gives the same answer to the same question."))
}

// ---------- comparing ----------
fn order(a: &Expr, b: &Expr) -> Option<(i32, Grade, &'static str)> {
    if let (Some(p), Some(q)) = (undecimal(a).as_rat(), undecimal(b).as_rat()) {
        return Some((if p < q { -1 } else { (p > q) as i32 }, Grade::EXACT, "Compared exactly as fractions"));
    }
    if let Some((o, p)) = check::order(a, b) {
        return Some((o as i32, Grade::proved(&p), "The checker proved the order with exact error bounds"));
    }
    let p = check::equal(a, b)?;
    Some((0, Grade::exact_or_proved(&p), "The checker proved that they are equal"))
}
fn value_of(t: &str) -> Option<Expr> {
    let t = t.trim();
    match t.strip_suffix('%') {
        Some(p) => Some(Expr::rat(rational(p)? / Rat::from(100))),
        None => Some(quod_engine::arith::canon(&undecimal(&constant(t)?))),
    }
}
fn side_by_side(c: &[(&str, &Expr)]) -> Body {
    Body::Table { head: vec!["number".into(), "decimal".into()], rows: c.iter().map(|(t, e)| vec![t.to_string(), short(e, 12)]).collect() }
}
fn comparing(t: &str) -> Option<Found> {
    const ASK: &[(&str, &str)] = &[
        ("is * greater|bigger|larger|more|higher than *", ">"),
        ("is * less|smaller|lower|fewer than *", "<"),
        ("is * equal|the-same|equivalent to|as *", "="),
        ("does * equal *", "="),
        ("are * and * equal|equivalent|the-same", "="),
        ("is * > *", ">"),
        ("is * < *", "<"),
        ("is * = *", "="),
        ("which (one) (number) (is) (the) bigger|larger|greater|more|biggest|largest|greatest|smaller|less|smallest|least * or *", "?"),
        ("what|which is bigger|larger|greater|more|smaller|less * or *", "?"),
        ("compare * and|with|to|vs *", "?"),
        ("* vs|versus *", "?"),
    ];
    for (p, op) in ASK {
        for c in fits(t, p) {
            let (Some(a), Some(b)) = (value_of(c[0]), value_of(c[1])) else { continue };
            let Some((o, g, why)) = order(&a, &b) else { continue };
            let sign = ["<", "=", ">"][(o + 1) as usize];
            let line = format!("{} {sign} {}", c[0], c[1]);
            let line = if *op == "?" { line } else { format!("{}: {line}", if *op == sign { "Yes" } else { "No" }) };
            let mut f = words_answer(format!("comparison of {} and {}", c[0], c[1]), "Comparison", line, why).card("table", "Side by side", side_by_side(&[(c[0], &a), (c[1], &b)]));
            f.answer.as_mut().unwrap().grade = g;
            if o != 0 {
                let d = neat(&call("Subtract", &[&a, &b]));
                f = f.rows("forms", "Difference", vec![Row::new("First minus second", &d, Grade::EXACT)]);
            }
            return Some(f);
        }
    }
    // The greatest of several
    if let Some(f) = try_fit(t, &["(what|which|find) (one) (is) (the) greatest|largest|biggest|highest|maximum|max|smallest|least|lowest|minimum|min (number|fraction|value) (of|from|among|in|:) (the) (numbers|fractions|following|list) *"], |c| {
        let up = has_word(t, &["greatest", "largest", "biggest", "highest", "maximum", "max"]);
        let v: Vec<(String, Expr)> = parts(&c[0].replace(" or ", ", ")).iter().map(|p| Some((p.clone(), value_of(p)?))).collect::<Option<_>>()?;
        let mut best = v.first().filter(|_| v.len() > 1)?;
        for x in &v[1..] {
            if order(&x.1, &best.1)?.0 == if up { 1 } else { -1 } {
                best = x;
            }
        }
        let pairs: Vec<(&str, &Expr)> = v.iter().map(|x| (x.0.as_str(), &x.1)).collect();
        Some(words_answer(format!("the {} of {}", if up { "greatest" } else { "smallest" }, v.iter().map(|x| x.0.as_str()).collect::<Vec<_>>().join(", ")), if up { "Greatest" } else { "Smallest" }, best.0.clone(), "Every number was compared exactly with the best one so far").value(&best.1).card("table", "Side by side", side_by_side(&pairs)))
    }) {
        return Some(f);
    }
    try_fit(t, &["(put|order|sort|arrange) (these) (numbers|fractions) (in) (order) (from) (least|smallest|lowest|ascending) (to|order) (greatest|largest|biggest|highest) *", "(put|order|sort|arrange) * (in) (order) (from) least|smallest|lowest|ascending (to|order) (greatest|largest|biggest|highest)", "order|sort (the) (numbers|fractions) *"], |c| {
        if !has_word(t, &["order", "sort", "arrange", "ascending"]) {
            return None;
        }
        let p = parts(c[0]);
        let mut v: Vec<(String, Expr)> = p.iter().map(|p| Some((p.clone(), value_of(p)?))).collect::<Option<_>>()?;
        if v.len() < 2 {
            return None;
        }
        // Insertion, so that every step is a comparison that was settled
        for k in 1..v.len() {
            let mut j = k;
            while j > 0 && order(&v[j].1, &v[j - 1].1)?.0 < 0 {
                v.swap(j, j - 1);
                j -= 1;
            }
        }
        let line = v.iter().map(|x| x.0.clone()).collect::<Vec<_>>().join(", ");
        let pairs: Vec<(&str, &Expr)> = v.iter().map(|x| (x.0.as_str(), &x.1)).collect();
        Some(words_answer(format!("{} from the smallest to the largest", c[0]), "In order", line, "Every pair of neighbours was compared exactly").card("table", "Side by side", side_by_side(&pairs)))
    })
}

// ---------- divisors ----------
/// Euclid's algorithm written out
fn euclid(a: &Int, b: &Int) -> Vec<Step> {
    let (mut a, mut b) = if a < b { (b.clone(), a.clone()) } else { (a.clone(), b.clone()) };
    let mut out = vec![];
    while !b.is_zero() && out.len() < 60 {
        let (q, r) = a.divrem(&b);
        out.push(Step::new(if out.is_empty() { "Divide the larger by the smaller" } else { "Divide the divisor by the remainder" }, format!("{a} = {q}*{b} + {r}")));
        (a, b) = (b, r);
    }
    out.push(Step::words(format!("The last remainder that is not zero is {a}: that is the greatest common divisor")));
    out
}
fn factor_text(n: &Int) -> Option<(Vec<(Int, u32)>, String)> {
    let (f, done) = prime::factor_with(n, 60_000_000);
    done.then(|| {
        let t = f.iter().map(|(p, k)| if *k == 1 { p.to_string() } else { format!("{p}^{k}") }).collect::<Vec<_>>().join(" * ");
        (f, t)
    })
}
fn divisors(n: &Int) -> Option<Vec<Int>> {
    let (f, done) = prime::factor_with(n, 60_000_000);
    if !done || f.iter().map(|p| p.1 as u64 + 1).product::<u64>() > 5000 {
        return None;
    }
    let mut out = vec![int(1)];
    for (p, k) in f {
        let old = out.clone();
        for j in 1..=k {
            out.extend(old.iter().map(|d| d * &p.pow(j as u64)));
        }
    }
    out.sort();
    Some(out)
}
fn sharing(t: &str) -> Option<Found> {
    let numbers = |t: &str| -> Option<Vec<Int>> {
        let t = t.trim();
        let t = if t.starts_with(['(', '{']) && quod_engine::natural::group(t) == Some(t.len()) { &t[1..t.len() - 1] } else { t };
        let mut v = parts(t);
        if v.len() == 1 {
            v = t.split(' ').map(str::to_string).collect();
        }
        v.iter().map(|p| natural_number(p)).collect::<Option<Vec<_>>>().filter(|v| v.len() >= 2 && v.iter().all(|n| !n.is_zero()))
    };
    let glue = |t: &str| t.replacen("gcd(", "gcd (", 1).replacen("lcm(", "lcm (", 1).replacen("hcf(", "hcf (", 1).replacen("gcf(", "gcf (", 1);
    let t = &glue(t);
    let shown = |v: &[Int]| v.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(", ");
    if let Some(f) = try_fit(t, &["(what|find) (is) (the) gcd|hcf|gcf (of) (the) (numbers) *", "(what|find) (is) (the) greatest|highest|largest common divisor|factor (of) (the) (numbers) *"], |c| {
        let v = numbers(c[0])?;
        let g = v.iter().skip(1).fold(v[0].clone(), |g, n| g.gcd(n));
        let p = number_answer(format!("greatest common divisor of {}", shown(&v)), "Greatest common divisor", &Expr::int(g.clone()), "Euclid's algorithm in exact whole numbers");
        let p = if let [a, b] = &v[..] { p.steps(euclid(a, b)) } else { p };
        let l = v.iter().skip(1).fold(v[0].clone(), |l, n| l.lcm(n));
        Some(p.rows("factors", "Prime factors", v.iter().filter_map(|n| Some(Row::new(n.to_string(), factor_text(n)?.1, Grade::EXACT))).collect()).rows("forms", "Also", vec![Row::new("Least common multiple", &Expr::int(l), Grade::EXACT)]).code(format!("GCD[{}]", shown(&v))))
    }) {
        return Some(f);
    }
    try_fit(t, &["(what|find) (is) (the) lcm (of) (the) (numbers) *", "(what|find) (is) (the) least|lowest|smallest common multiple|denominator (of) (the) (numbers) *"], |c| {
        let v = numbers(c[0])?;
        let l = v.iter().skip(1).fold(v[0].clone(), |l, n| l.lcm(n));
        let p = number_answer(format!("least common multiple of {}", shown(&v)), "Least common multiple", &Expr::int(l.clone()), "Exact whole-number arithmetic");
        let p = if let [a, b] = &v[..] {
            let g = a.gcd(b);
            p.steps(vec![Step::new("Find the greatest common divisor", format!("gcd({a}, {b}) = {g}")), Step::new("Multiply the numbers and divide by it", format!("{a}*{b}/{g} = {l}"))])
        } else {
            p
        };
        Some(p.rows("factors", "Prime factors", v.iter().filter_map(|n| Some(Row::new(n.to_string(), factor_text(n)?.1, Grade::EXACT))).collect()).code(format!("LCM[{}]", shown(&v))))
    })
}
fn factors(t: &str) -> Option<Found> {
    if let Some(f) = try_fit(t, &["(what|list|find) (are) (all) (the) (positive) factors|divisors of *"], |c| {
        let n = natural_number(c[0]).filter(|n| !n.is_zero())?;
        let d = divisors(&n)?;
        let line = d.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(", ");
        let v = Expr::list(d.iter().map(|n| Expr::int(n.clone())).collect());
        let mut p = words_answer(format!("factors of {n}"), "Factors", line, "Every product of prime powers of the number, so none is missing").code(format!("Divisors[{n}]"));
        p.answer.as_mut().unwrap().value = Some(v);
        let pairs: Vec<Vec<String>> = d.iter().take(d.len().div_ceil(2)).map(|a| vec![a.to_string(), (&n / a).to_string()]).take(40).collect();
        Some(p.table("In pairs", &["factor", "times"], pairs).rows("forms", "Also", vec![Row::new("How many", d.len().to_string(), Grade::EXACT), Row::new("Prime factors", factor_text(&n)?.1, Grade::EXACT), Row::new("Their sum", d.iter().fold(int(0), |s, d| s + d).to_string(), Grade::EXACT)]))
    }) {
        return Some(f);
    }
    if let Some(f) = try_fit(&t.replace("phi(", "phi (").replace("totient(", "totient ("), &["(what|find) (is) (the) (euler|euler's|eulers) phi|totient (function) (of) (for) *"], |c| {
        let n = natural_number(c[0].trim_matches(['(', ')'])).filter(|n| !n.is_zero())?;
        let (f, _) = factor_text(&n)?;
        // n times (1 - 1/p) for every prime p in it
        let v = f.iter().fold(Rat::from(n.clone()), |s, (p, _)| s * (Rat::one() - Rat::one() / Rat::from(p.clone())));
        let how = f.iter().map(|(p, _)| format!("(1 - 1/{p})")).collect::<Vec<_>>().join("*");
        Some(number_answer(format!("how many of 1 to {n} have no common factor with {n}"), "Euler's phi", &Expr::rat(v), "From the prime factors, exactly").steps(vec![Step::new("One factor for every prime", if how.is_empty() { "1".into() } else { format!("{n}*{how}") })]).as_usual("phi is read as Euler's function that counts numbers without a common factor"))
    }) {
        return Some(f);
    }
    if let Some(f) = try_fit(t, &["(what|find) (is) (the) sum of (the) (all) (positive) divisors|factors of *"], |c| {
        let n = natural_number(c[0])?;
        let v = divisors(&n)?;
        let s = v.iter().fold(int(0), |s, d| s + d.clone());
        Some(number_answer(format!("sum of the divisors of {n}"), "Sum of divisors", &Expr::from(s), "All divisors were listed and added").note(format!("The number itself is included; without it the sum is {}.", v.iter().fold(int(0), |s, d| s + d.clone()) - n.clone())))
    }) {
        return Some(f);
    }
    if let Some(f) = try_fit(t, &["(what|find) (is) (the) (modular|multiplicative) inverse of * mod|modulo *", "(what|find) (is) (the) (modular|multiplicative) (inverse) * inverse mod|modulo *"], |c| {
        inverse(&natural_number(c[0])?, &natural_number(c[1])?)
    }) {
        return Some(f);
    }
    if let Some(f) = try_fit(t, &["how many factors|divisors does|do * have", "how many factors|divisors (are) (there) of|in *", "(the) number of factors|divisors of *"], |c| {
        let n = natural_number(c[0]).filter(|n| !n.is_zero())?;
        let (f, text) = factor_text(&n)?;
        let k: u64 = f.iter().map(|p| p.1 as u64 + 1).product();
        let prod = f.iter().map(|p| format!("({} + 1)", p.1)).collect::<Vec<_>>().join("*");
        let p = number_answer(format!("number of factors of {n}"), "Number of factors", &i(k as i64), "Each prime can be used 0, 1, ... up to its power, independently");
        Some(if f.is_empty() { p } else { p.steps(vec![Step::new("Prime factors", format!("{n} = {text}")), Step::new("Add one to each power and multiply", format!("{prod} = {k}"))]) })
    }) {
        return Some(f);
    }
    if let Some(f) = try_fit(t, &["(what|list) (are) (the) (first) * multiples of *", "(what|list) (are) (the) multiples of *"], |c| {
        let (k, n) = match c {
            [k, n] => (small(k, 200).or_else(|| SMALL.iter().position(|w| w == k).map(|k| k as u64))?, natural_number(n)?),
            [n] => (12, natural_number(n)?),
            _ => return None,
        };
        let line = (1..=k).map(|j| (&n * &int(j as i64)).to_string()).collect::<Vec<_>>().join(", ");
        Some(words_answer(format!("first {k} multiples of {n}"), "Multiples", if c.len() == 1 { format!("{line}, ...") } else { line }, "Exact whole-number arithmetic"))
    }) {
        return Some(f);
    }
    let yes = |b: bool, y: String, n: String| if b { format!("Yes: {y}") } else { format!("No: {n}") };
    // In brackets these are vectors: there is one number that takes each part to the other
    if let Some(f) = try_fit(t, &["is * a (scalar) multiple of *"], |c| {
        let v = |t: &str| parts(t.strip_prefix(['(', '[', '{', '<'])?.strip_suffix([')', ']', '}', '>'])?).iter().map(|x| constant(x).map(|e| quod_engine::arith::canon(&undecimal(&e)))?.as_rat()).collect::<Option<Vec<_>>>().filter(|v| v.len() > 1);
        let (a, b) = (v(c[0])?, v(c[1])?);
        let k = b.iter().position(|x| !x.is_zero()).filter(|_| a.len() == b.len())?;
        let k = &a[k] / &b[k];
        let fits = a.iter().zip(&b).all(|(a, b)| *a == &k * b);
        Some(words_answer(format!("is {} a multiple of {}?", c[0], c[1]), "Multiple", yes(fits, format!("{} is {k} times {}", c[0], c[1]), "no one number takes every part of the second to that of the first".into()), "Each part was compared"))
    }) {
        return Some(f);
    }
    if let Some(f) = try_fit(t, &["is * divisible|a-multiple by|of *", "is * a factor|divisor of *", "does * divide|go-into *"], |c| {
        let (a, b) = (natural_number(c[0])?, natural_number(c[1])?);
        let (n, d) = if has_word(t, &["divisible", "multiple"]) { (a, b) } else { (b, a) };
        if d.is_zero() {
            return None;
        }
        let (q, r) = n.divrem(&d);
        Some(words_answer(format!("is {n} divisible by {d}?"), "Divisibility", yes(r.is_zero(), format!("{n} = {d} * {q}"), format!("{n} = {d} * {q} + {r}, so {r} is left over")), "Exact division with remainder"))
    }) {
        return Some(f);
    }
    if let Some(f) = try_fit(t, &["is * (an) even|odd (number)", "is * even or odd", "is * odd or even"], |c| {
        let n = natural_number(c[0])?;
        let even = n.is_even();
        let what = format!("{n} is {}", if even { "even" } else { "odd" });
        let line = if t.contains(" or ") { what } else { format!("{}: {what}", if has_word(t, &["even"]) == even { "Yes" } else { "No" }) };
        Some(words_answer(format!("is {n} even or odd?"), "Even or odd", line, "Decided by the last digit"))
    }) {
        return Some(f);
    }
    if let Some(f) = try_fit(t, &["is * a perfect|square square|cube|number", "is * a square|cube (number)", "is * a perfect square|cube|number"], |c| {
        let n = natural_number(c[0]).filter(|n| !n.is_zero())?;
        let k = if has_word(t, &["square"]) { 2 } else if has_word(t, &["cube"]) { 3 } else { 0 };
        if k == 0 {
            let d = divisors(&n)?;
            let own = &d[..d.len() - 1];
            let s = own.iter().fold(int(0), |s, d| s + d);
            let sum = if own.len() <= 24 { format!("{} = {s}", own.iter().map(|d| d.to_string()).collect::<Vec<_>>().join(" + ")) } else { format!("they add up to {s}") };
            return Some(words_answer(format!("is {n} a perfect number?"), "Perfect number", yes(s == n, format!("its smaller factors add up to it, {sum}"), format!("its smaller factors give {sum}")), "A perfect number equals the sum of its smaller factors, and all of them were added"));
        }
        let r = n.root(k);
        let word = if k == 2 { "square" } else { "cube" };
        let next = &r + &int(1);
        Some(words_answer(format!("is {n} a perfect {word}?"), "Perfect power", yes(r.pow(k) == n, format!("{n} = {r}^{k}"), format!("it lies between {r}^{k} = {} and {next}^{k} = {}", r.pow(k), next.pow(k))), "Exact whole-number roots"))
    }) {
        return Some(f);
    }
    try_fit(t, &["is * (a|an) rational|irrational (number)"], |c| {
        let e = quod_engine::arith::canon(&undecimal(&constant(c[0])?));
        let want = has_word(t, &["rational"]);
        // Rational if it simplifies to a fraction; a root in lowest terms that remains is not
        let is = match e.as_rat() {
            Some(_) => true,
            None => match e.args_of("Power") {
                Some([b, p]) if b.as_rat().is_some_and(|b| !b.is_neg()) && p.as_rat().is_some_and(|p| !p.is_int()) => false,
                _ if e.is_sym("Pi") || e.is_sym("E") || e.is_sym("GoldenRatio") => false,
                _ => return None,
            },
        };
        let line = yes(want == is, format!("{} is {}", c[0], if is { "rational" } else { "irrational" }), format!("{} is {}", c[0], if is { "rational" } else { "irrational" }));
        let why = if is { "It is a fraction of whole numbers" } else if e.args_of("Power").is_some() { "The root of a fraction is rational only if it comes out exactly, and this one does not" } else { "A classical theorem" };
        Some(words_answer(format!("is {} {}?", c[0], if want { "rational" } else { "irrational" }), "Kind of number", line, why))
    })
}
fn primes(t: &str) -> Option<Found> {
    let sieve = |hi: u64| {
        let mut s = vec![true; hi as usize + 1];
        s.iter_mut().take(2).for_each(|b| *b = false);
        let mut p = 2;
        while p * p <= hi as usize {
            if s[p] {
                (p * p..=hi as usize).step_by(p).for_each(|k| s[k] = false);
            }
            p += 1;
        }
        s.iter().enumerate().filter(|x| *x.1).map(|x| x.0 as u64).collect::<Vec<_>>()
    };
    let show = |v: &[u64]| {
        let t = v.iter().take(1000).map(|n| n.to_string()).collect::<Vec<_>>().join(", ");
        if v.len() > 1000 { format!("{t}, ...") } else { t }
    };
    const TOP: u64 = 5_000_000;
    if let Some(f) = try_fit(t, &["(what|find) (is) (the) * prime (number)"], |c| {
        // "is 97 prime" asks something else
        if t.to_lowercase().starts_with("is ") {
            return None;
        }
        let n = position(c[0], 300_000).filter(|n| *n > 0)?;
        // The n-th prime is below n (ln n + ln ln n) for n > 5
        let x = n as f64;
        let v = sieve(if n < 6 { 15 } else { (x * (x.ln() + x.ln().ln())) as u64 + 1 });
        let p = v[n as usize - 1];
        Some(number_answer(format!("prime number {n} in order"), "Prime number", &i(p as i64), "Counted with a sieve that leaves out no number").code(format!("Prime[{n}]")))
    }) {
        return Some(f);
    }
    if let Some(f) = try_fit(t, &["(what|list) (are) (the) (all) (list) (of) primes|prime (numbers) between|from * and|to *", "how many primes|prime (numbers) (are) (there) between|from * and|to *"], |c| {
        let (a, b) = (small(c[0], TOP)?, small(c[1], TOP)?);
        let v: Vec<u64> = sieve(b.max(2)).into_iter().filter(|p| *p >= a && *p <= b).collect();
        Some(prime_list(format!("prime numbers from {a} to {b}"), t, &v, show(&v)))
    }) {
        return Some(f);
    }
    if let Some(f) = try_fit(t, &["(what|list) (are) (the) (all) primes|prime (numbers) up-to|below|under|less-than|to *", "how many primes|prime (numbers) (are) (there) up-to|below|under|less-than|smaller-than *"], |c| {
        let b = small(c[0], TOP)?;
        let strict = has_word(t, &["below", "under", "less"]);
        let v: Vec<u64> = sieve(b.max(2)).into_iter().filter(|p| *p < b || *p == b && !strict).collect();
        Some(prime_list(format!("prime numbers {} {b}", if strict { "below" } else { "up to" }), t, &v, show(&v)))
    }) {
        return Some(f);
    }
    if let Some(f) = try_fit(t, &["(what|list) (are) (the) first * primes|prime (numbers)"], |c| {
        let n = small(c[0], 1000).or_else(|| SMALL.iter().position(|w| *w == c[0]).map(|k| k as u64)).filter(|n| *n > 0)?;
        let v: Vec<u64> = sieve(8000).into_iter().take(n as usize).collect();
        Some(words_answer(format!("first {n} prime numbers"), "Prime numbers", show(&v), "Found with a sieve that leaves out no number"))
    }) {
        return Some(f);
    }
    try_fit(t, &["(what|find) (is) (the) next|smallest|first prime (number) after|above|over|greater-than *", "(what|find) (is) (the) largest|greatest|biggest|previous|last prime (number) below|under|before|less-than *"], |c| {
        let n = natural_number(c[0])?;
        let up = has_word(t, &["after", "above", "over", "greater"]);
        let p = if up {
            prime::next_prime(&n)?
        } else {
            let mut k = &n - &int(1);
            while k > int(1) && !prime::is_prime(&k)? {
                k = k - int(1);
            }
            if k < int(2) {
                return None;
            }
            k
        };
        let g = check::primality(&p).filter(|r| r.0);
        let f = number_answer(format!("{} prime number {} {n}", if up { "first" } else { "last" }, if up { "after" } else { "before" }), "Prime number", &Expr::int(p), "Every number in between was tested and is not prime");
        g.map(|_| f)
    })
}
fn prime_list(read: String, t: &str, v: &[u64], list: String) -> Found {
    if t.to_lowercase().starts_with("how many") {
        return number_answer(format!("how many {read}"), "How many", &i(v.len() as i64), "Counted with a sieve that leaves out no number").note(list);
    }
    let p = words_answer(read, "Prime numbers", if v.is_empty() { "none".into() } else { list }, "Found with a sieve that leaves out no number");
    p.note(format!("There are {} of them.", v.len()))
}

// ---------- division with remainder ----------
fn long_division(t: &str) -> Option<Found> {
    try_fit(t, &["long division (of) * by|/ *", "divide * by * (with|and) (find|show|give) (the) remainder|(long)-division", "* divided by * with|and (a) (the) remainder", "(what|find) (is) (the) remainder (when|of) * (is) divided by *", "(what|find) (is) (the) remainder of * / *", "(what|find) (is) (the) quotient and remainder of|when * (is) divided|/ (by) *"], |c| {
        let (a, b) = (natural_number(c[0])?, natural_number(c[1]).filter(|b| !b.is_zero())?);
        let (q, r) = a.divrem(&b);
        let only = t.to_lowercase().contains("remainder of") || has_word(t, &["when"]) && !has_word(t, &["quotient"]);
        let line = if only { r.to_string() } else { format!("{q} remainder {r}") };
        let mut rows = vec![];
        let mut rest = int(0);
        for d in a.to_string().bytes().take(60) {
            let v = &rest * &int(10) + int((d - b'0') as i64);
            let (k, left) = v.divrem(&b);
            if !k.is_zero() || !rows.is_empty() {
                rows.push(vec![v.to_string(), k.to_string(), (&k * &b).to_string(), left.to_string()]);
            }
            rest = left;
        }
        let p = words_answer(format!("{a} divided by {b}, with remainder"), "Division with remainder", line, "Exact division; quotient times divisor plus remainder gives the number back");
        let p = p.steps(vec![Step::new("Check", format!("{a} = {b}*{q} + {r}"))]);
        let p = if only { p.value(&Expr::from(r.clone())) } else { p };
        Some(if rows.len() > 1 { p.table("Digit by digit", &["bring down", "goes in", "take away", "left"], rows) } else { p })
    })
}

// ---------- compound measures ----------
/// 5 feet 7 inches, 2 hours 30 minutes, 5'7": one amount in several units of the same kind
fn compound(t: &str) -> Option<Vec<(Rat, String)>> {
    let mut t = t.trim().to_string();
    if let Some((f, r)) = t.split_once('\'').map(|(f, r)| (f.to_string(), r.to_string())) {
        let r = r.trim().trim_end_matches(['"', '\'']).trim();
        t = if r.is_empty() { format!("{f} feet") } else { format!("{f} feet {r} inches") };
    }
    let t = t.replace(" and ", " ").replace(',', " ");
    let mut out = vec![];
    let mut w = t.split_whitespace().peekable();
    while let Some(n) = w.next() {
        let k = n.find(|c: char| c.is_alphabetic()).unwrap_or(n.len());
        let v = Rat::parse(&n[..k])?;
        let mut u = n[k..].to_string();
        while let Some(x) = w.next_if(|x| !x.starts_with(|c: char| c.is_ascii_digit())) {
            u = format!("{u} {x}").trim().into();
        }
        let c = units::convert(&Rat::one(), &u, &u)?.ok()?;
        out.push((v, c.from));
    }
    Some(out)
}
fn measures(t: &str) -> Option<Found> {
    let total = |v: &[(Rat, String)], to: &str| -> Option<(Rat, String)> {
        let mut s = Rat::zero();
        let mut name = String::new();
        for (n, u) in v {
            let c = units::convert(n, u, to)?.ok()?;
            if c.offset {
                return None;
            }
            s = s + c.value;
            name = c.to;
        }
        Some((s, name))
    };
    // 30 mpg in l/100km: one is distance per fuel, the other fuel per distance
    if let Some(f) = try_fit(t, &["(convert) * (us) mpg|miles-per-gallon in|to|into l/100km|l/100 (km)", "(convert) * (us) mpg|miles-per-gallon in|to|into litres|liters per 100 km|kilometers|kilometres", "(convert) * l/100km|l/100 (km) in|to|into (us) mpg"], |c| {
        let v = rational(c[0]).filter(|v| *v > Rat::zero())?;
        // litres in a gallon over hundreds of kilometres in a mile
        let k = &(&unit::size("gal") * &Rat::from(100_000_000)) / &unit::size("mi");
        let r = &k / &v;
        let to = if t.to_lowercase().trim_end().ends_with("mpg") { "miles per gallon" } else { "litres per 100 km" };
        let line = plain(&round_to(&r, 4));
        let p = Found::new(AREA, format!("{} {} in {to}", plain(&v), if to.starts_with('m') { "litres per 100 km" } else { "miles per gallon" })).answer("Fuel use", vec![line.into()], Grade::EXACT, "Exact arithmetic with the legal definitions of the units, rounded to four decimals at the end");
        let mut p = p.value(&Expr::rat(r)).as_usual("A gallon is the US gallon of 3.785411784 litres");
        p.answer.as_mut()?.unit = Some(to.into());
        Some(p.note("The two measures are reciprocals, so more miles per gallon means fewer litres per 100 km."))
    }) {
        return Some(f);
    }
    let say = |v: &[(Rat, String)]| v.iter().map(|(n, u)| format!("{} {u}", if finite(n) { plain(n) } else { n.to_string() })).collect::<Vec<_>>().join(" ");
    // 170 cm in feet and inches
    const PAIRS: &[(&str, &str, &str, i64)] = &[("feet", "inches", "ft", 12), ("foot", "inches", "ft", 12), ("pounds", "ounces", "lb", 16), ("stone", "pounds", "stone", 14), ("hours", "minutes", "hours", 60), ("minutes", "seconds", "minutes", 60)];
    if let Some(f) = try_fit(t, &["(convert|what|how) (is|much) (is) * in|to|into * and *"], |c| {
        let v = compound(c[0])?;
        let (a, b, unit, k) = PAIRS.iter().find(|p| p.0 == c[1] && p.1 == c[2])?;
        let (x, _) = total(&v, unit)?;
        let whole = x.floor();
        let rest = (&x - &Rat::from(whole.clone())) * Rat::from(*k);
        let near = round_to(&rest, 2);
        // 5 feet 12 inches is 6 feet
        let (whole, near) = if near == Rat::from(*k) { (whole + int(1), Rat::zero()) } else { (whole, near) };
        let exact = near == rest;
        Some(
            Found::new("units", format!("{} in {a} and {b}", say(&v)))
                .answer("Unit conversion", vec![format!("{}{whole} {a} {} {b}", if exact { "" } else { "about " }, plain(&near)).into()], Grade::EXACT, if exact { "Exact arithmetic with the legal definitions of the units" } else { "Exact arithmetic with the legal definitions of the units, rounded to a hundredth at the end" })
                .value(&Expr::rat(x)),
        )
    }) {
        return Some(f);
    }
    try_fit(t, &["(convert|what|how) (is|much|many) (is) * in|to|into *", "how many * in|are-in *"], |c| {
        let (v, to) = if t.to_lowercase().starts_with("how many") { (compound(c[1])?, c[0]) } else { (compound(c[0])?, c[1]) };
        if v.len() < 2 && !c[0].contains('\'') {
            return None;
        }
        let (s, name) = total(&v, to)?;
        let e = Expr::rat(s.clone());
        let line = format!("{} {name}", if finite(&s) && plain(&s).len() < 16 { plain(&s) } else { short(&e, 10) });
        let steps = v.iter().map(|(n, u)| Some(Step::words(format!("{} {u} = {} {name}", plain(n), short(&Expr::rat(units::convert(n, u, to)?.ok()?.value), 10))))).collect::<Option<Vec<_>>>()?;
        let mut p = Found::new("units", format!("{} in {name}", say(&v))).answer("Unit conversion", vec![line.into()], Grade::EXACT, "Exact arithmetic with the legal definitions of the units").steps(steps);
        p.answer.as_mut().unwrap().value = Some(e);
        Some(p)
    })
}

// ---------- sequences ----------
fn sequence_values(t: &str) -> Option<Vec<Rat>> {
    let t = t.trim().trim_matches(['{', '}', '[', ']']).trim().trim_end_matches(['?', '_', '…', '.', ',', ' ']);
    let v: Vec<Rat> = t.split([',', ' ']).filter(|p| !p.trim().is_empty()).map(|p| rational(p)).collect::<Option<_>>()?;
    (v.len() >= 3).then_some(v)
}
enum Rule {
    Arithmetic(Rat),
    Geometric(Rat),
    /// Values of a polynomial: coefficients in n counted from 1
    Polynomial(Vec<Rat>),
    /// a(n) = p a(n-1) + q a(n-2)
    Linear(Rat, Rat),
}
/// The simplest rule that fits every term, with at least one term left over to confirm it.
fn rule(v: &[Rat]) -> Option<Rule> {
    let d = &v[1] - &v[0];
    if v.windows(2).all(|w| &w[1] - &w[0] == d) {
        return Some(Rule::Arithmetic(d));
    }
    if v.iter().all(|x| !x.is_zero()) {
        let r = &v[1] / &v[0];
        if v.windows(2).all(|w| &w[1] / &w[0] == r) {
            return Some(Rule::Geometric(r));
        }
    }
    // Differences of differences: degree 2 needs four terms, degree 3 five
    let mut rows = vec![v.to_vec()];
    while rows.last()?.len() > 1 {
        let next: Vec<Rat> = rows.last()?.windows(2).map(|w| &w[1] - &w[0]).collect();
        let flat = next.len() >= 2 && next.iter().all(|x| *x == next[0]);
        rows.push(next);
        if flat {
            // Newton's form, multiplied out
            let mut poly = vec![Rat::zero()];
            let mut basis = vec![Rat::one()];
            for (k, r) in rows.iter().enumerate() {
                poly.resize(basis.len().max(poly.len()), Rat::zero());
                for (p, b) in poly.iter_mut().zip(&basis) {
                    *p = &*p + &(b * &r[0]);
                }
                // times (n - 1 - k)/(k + 1)
                let mut next = vec![Rat::zero(); basis.len() + 1];
                for (j, b) in basis.iter().enumerate() {
                    next[j + 1] = &next[j + 1] + b;
                    next[j] = &next[j] - &(b * &Rat::from(k as i64 + 1));
                }
                basis = next.iter().map(|b| b / &Rat::from(k as i64 + 1)).collect();
            }
            return Some(Rule::Polynomial(poly));
        }
    }
    if v.len() >= 5 {
        // Solve for p, q from the first four terms; the others confirm
        let det = &(&v[1] * &v[1]) - &(&v[0] * &v[2]);
        if !det.is_zero() {
            let p = (&(&v[2] * &v[1]) - &(&v[0] * &v[3])) / det.clone();
            let q = (&(&v[1] * &v[3]) - &(&v[2] * &v[2])) / det;
            if v.windows(3).all(|w| w[2] == &(&p * &w[1]) + &(&q * &w[0])) {
                return Some(Rule::Linear(p, q));
            }
        }
    }
    None
}
fn term(v: &[Rat], r: &Rule, n: u64) -> Option<Rat> {
    Some(match r {
        Rule::Arithmetic(d) => &v[0] + &(d * &Rat::from(n as i64 - 1)),
        Rule::Geometric(q) if n < 5000 => &v[0] * &q.pow(n as i64 - 1),
        Rule::Polynomial(p) => p.iter().rev().fold(Rat::zero(), |s, c| s * Rat::from(n as i64) + c),
        Rule::Linear(p, q) if n < 5000 => {
            let mut w = v[..2].to_vec();
            while (w.len() as u64) < n {
                let k = w.len();
                w.push(&(p * &w[k - 1]) + &(q * &w[k - 2]));
            }
            w[n as usize - 1].clone()
        }
        _ => return None,
    })
}
fn describe(v: &[Rat], r: &Rule) -> (String, Option<Expr>) {
    let n = Expr::sym("n");
    let e = |r: &Rat| Expr::rat(r.clone());
    let plus = |a: Vec<Expr>| quod_engine::arith::canon(&Expr::call("Plus", a));
    match r {
        Rule::Arithmetic(d) => (format!("each term is the one before plus {d}"), Some(plus(vec![Expr::call("Times", vec![e(d), n]), e(&(&v[0] - d))]))),
        Rule::Geometric(q) => (format!("each term is the one before times {q}"), Some(Expr::call("Times", vec![e(&v[0]), Expr::call("Power", vec![e(q), plus(vec![n, i(-1)])])]))),
        Rule::Polynomial(p) => {
            let f = plus(p.iter().enumerate().map(|(k, c)| Expr::call("Times", vec![e(c), Expr::call("Power", vec![n.clone(), i(k as i64)])])).collect());
            (format!("the differences of order {} are constant", p.len() - 1), Some(f))
        }
        Rule::Linear(p, q) if p.is_one() && q.is_one() => ("each term is the sum of the two before it".into(), None),
        Rule::Linear(p, q) => (format!("each term is {p} times the one before plus {q} times the one before that"), None),
    }
}
const CATCH: &str = "The simplest rule that fits every term given. Other rules fit them too, so the next term is a good guess, not a fact";
fn sequences(t: &str) -> Option<Result<Found, String>> {
    let next = [
        "(what|find) (is|comes) (the) next (term|number) (in|of) (the) (sequence|series|pattern) *",
        "(what|which) (number) (comes) next (in) (the) (sequence|series) *",
        "* (what) (is) (the) next (term|number)",
        "* (what) (comes) next",
        "continue (the) (sequence) *",
        "sequence *",
        "* sequence",
        "next (three|two|few) (terms|numbers) (of|in) (the) (sequence) *",
    ];
    if let Some(r) = try_fit(t, &next, |c| {
        let v = sequence_values(c[0])?;
        let shown = v.iter().map(|r| r.to_string()).collect::<Vec<_>>().join(", ");
        let Some(r) = rule(&v) else {
            return Some(Err(format!("No simple rule was found for {shown}. It is not arithmetic, geometric, polynomial or a sum of earlier terms, or there are too few terms to tell.")));
        };
        let n = v.len() as u64;
        let more: Vec<String> = (1..=5).filter_map(|k| term(&v, &r, n + k)).map(|t| t.to_string()).collect();
        let (words, f) = describe(&v, &r);
        let mut p = Found::new("sequences", format!("the sequence {shown}, ...")).answer("Next term", vec![more.first()?.clone().into()], Grade::ESTIMATE, CATCH);
        p = p.value(&Expr::rat(term(&v, &r, n + 1)?));
        let mut rows = vec![Row::new("Rule", words, Grade::EXACT)];
        if let Some(f) = f {
            rows.push(Row::new("Term number n", &f, Grade::EXACT));
        }
        rows.push(Row::new("Goes on", more.join(", "), Grade::ESTIMATE));
        let bars = v.iter().map(|r| (r.to_f64(), false)).chain(more.iter().filter_map(|t| Some((rational(t)?.to_f64(), true)))).enumerate().map(|(k, (v, m))| ((k + 1).to_string(), v, m)).collect();
        Some(Ok(p.rows("properties", "The rule", rows).card("terms", "Terms", Body::Bars(bars))))
    }) {
        return Some(r);
    }
    if let Some(r) = try_fit(t, &["(what|find) (is) (the) (formula) (for) (the) * term|formula of|for|in (the) (sequence|series) *"], |c| {
        let v = sequence_values(c[1])?;
        let r = rule(&v);
        let shown = v.iter().map(|r| r.to_string()).collect::<Vec<_>>().join(", ");
        let Some(r) = r else { return Some(Err(format!("No simple rule was found for {shown}."))) };
        let (words, f) = describe(&v, &r);
        if matches!(c[0].to_lowercase().as_str(), "nth" | "n-th" | "general" | "explicit") {
            let line = f.map_or(Piece::from(words.clone()), |f| Piece::from(&f));
            let mut p = Found::new("sequences", format!("rule for {shown}, ...")).answer("Term number n", vec![line.clone()], Grade::ESTIMATE, "The simplest rule that fits every term given. Other rules fit them too");
            p.answer.as_mut().unwrap().value = line.math;
            return Some(Ok(p.note(format!("In words: {words}."))));
        }
        let n = position(c[0], 1_000_000).filter(|n| *n > 0)?;
        Some(Ok(Found::new("sequences", format!("term number {n} of {shown}, ...")).answer("Term", vec![Piece::from(Expr::rat(term(&v, &r, n)?))], Grade::ESTIMATE, CATCH.replace("the next term", "this term")).value(&Expr::rat(term(&v, &r, n)?)).note(format!("In words: {words}."))))
    }) {
        return Some(r);
    }
    if let Some(f) = try_fit(t, &["(what|find) (is) (the) * fibonacci (number)", "fibonacci (number) (sequence) *", "(what|list) (are) (the) first * fibonacci numbers", "(what|list) (are) (the) first * (numbers|terms) (of) (the) fibonacci (sequence|numbers)"], |c| {
        let first = has_word(t, &["first"]) && c[0].chars().all(|c| c.is_ascii_digit());
        let n = position(c[0], 100_000)?;
        let mut v = vec![int(0), int(1)];
        while v.len() as u64 <= n {
            let k = v.len();
            v.push(&v[k - 1] + &v[k - 2]);
        }
        if first {
            return Some(words_answer(format!("first {n} Fibonacci numbers"), "Fibonacci numbers", v[1..=n.min(500) as usize].iter().map(|n| n.to_string()).collect::<Vec<_>>().join(", "), "Each is the sum of the two before it").as_usual("The sequence is counted from 1, 1, 2, 3"));
        }
        Some(number_answer(format!("Fibonacci number {n}"), "Fibonacci number", &Expr::int(v[n as usize].clone()), "Each is the sum of the two before it, added up exactly").as_usual("Counted from F(1) = 1, F(2) = 1").code(format!("Fibonacci[{n}]")))
    }) {
        return Some(Ok(f));
    }
    series(t).map(Ok)
}
/// An arithmetic or geometric sequence given by its first term and its step.
fn progression(t: &str) -> Option<Result<Found, String>> {
    const GIVEN: &str = "arithmetic|geometric sequence|progression|series (with|where|having|if|:) (first-term|a|a1|a_1|a₁|start|starting) (=|is|of|at|with) * (and) (common) difference|ratio|d|r (=|is|of) *";
    let t = &t.split_whitespace().collect::<Vec<_>>().join(" ").replace('=', " = ").replace("  ", " ");
    let ask = [
        (format!("(what|find) (is) (the) * term (of|in) (the|an|a) {GIVEN}"), 'n', 0),
        (format!("(the) (an) {GIVEN} (,) (find|what-is) (the) * term"), 'n', 2),
        (format!("(the) (an) {GIVEN} (,) (find|list|show|what) (are) (the) first * terms"), 'l', 2),
        (format!("(what|find|list) (are) (the) first * terms (of|in) (the|an|a) {GIVEN}"), 'l', 0),
        (format!("(what|find) (is) (the) sum of (the) first * terms (of|in) (the|an|a) {GIVEN}"), 's', 0),
        (format!("(the) (an) {GIVEN} (,) (find|what-is) (the) sum (of) (the) (first) * terms"), 's', 2),
    ];
    ask.iter().find_map(|(p, kind, at)| try_fit(t, &[p.as_str()], |c| {
        let n = position(c[*at], 100_000).filter(|n| *n > 0)?;
        let rest: Vec<&str> = c.iter().enumerate().filter(|x| x.0 != *at).map(|x| *x.1).collect();
        let (a, d) = (rational(rest[0])?, rational(rest[1])?);
        let geometric = has_word(t, &["geometric"]);
        // A ratio belongs to a geometric sequence and a difference to an arithmetic one
        if geometric == has_word(t, &["difference", "d"]) || !geometric && has_word(t, &["ratio", "r"]) {
            return None;
        }
        if geometric && n > 5000 {
            return Some(Err("This number would be too long to write down. Ask for a smaller one".into()));
        }
        let term = |k: u64| if geometric { &a * &d.pow(k as i64 - 1) } else { &a + &(&d * &Rat::from(k as i64 - 1)) };
        let what = format!("{} sequence with first term {a} and {} {d}", if geometric { "geometric" } else { "arithmetic" }, if geometric { "ratio" } else { "difference" });
        let (rule, name) = if geometric { (format!("{a}*({d})^(n - 1)"), "first term times the ratio to the power n - 1") } else { (format!("{a} + (n - 1)*({d})"), "first term plus n - 1 differences") };
        let steps = vec![Step::new(format!("Term number n is the {name}"), rule)];
        Some(Ok(match kind {
            'n' => number_answer(format!("term number {n} of the {what}"), "Term", &Expr::rat(term(n)), "The formula for the terms, in exact arithmetic").steps(steps),
            'l' => words_answer(format!("first {n} terms of the {what}"), "Terms", (1..=n.min(200)).map(|k| term(k).to_string()).collect::<Vec<_>>().join(", ") + if n > 200 { ", ..." } else { "" }, "The formula for the terms, in exact arithmetic").steps(steps),
            _ => {
                let s = if geometric && !d.is_one() { &(&a * &(&d.pow(n as i64) - &Rat::one())) / &(&d - &Rat::one()) } else { &(&Rat::from(n as i64) * &(&a + &term(n))) / &Rat::from(2) };
                number_answer(format!("sum of the first {n} terms of the {what}"), "Sum", &Expr::rat(s), if geometric { "The formula for a geometric series" } else { "The number of terms times the mean of the first and the last" })
            }
        }))
    }))
}
/// 1 + 2 + 3 + ... + 100 and sums in words
fn series(t: &str) -> Option<Found> {
    let sum = |a: Rat, d: Rat, z: Rat, read: String| -> Option<Found> {
        if d.is_zero() {
            return None;
        }
        let n = &(&(&z - &a) / &d) + &Rat::one();
        if !n.is_int() || n <= Rat::zero() {
            return None;
        }
        let s = &(&n * &(&a + &z)) / &Rat::from(2);
        Some(number_answer(read, "Sum", &Expr::rat(s.clone()), "The formula for an arithmetic series: number of terms times the mean of first and last").steps(vec![Step::new("Count the terms", format!("({z} - {a})/{d} + 1 = {n}")), Step::new("Multiply by half the sum of the first and last", format!("{n}*({a} + {z})/2 = {s}"))]))
    };
    let bare = fits(t, "(what|find) (is) (the) sum of (the) (arithmetic|geometric) (series|sequence|progression) *").first().map_or(t, |c| c[0]);
    let flat = bare.replace('…', "...").replace(' ', "");
    if let Some((a, b)) = flat.split_once("+...+") {
        let v: Vec<Rat> = a.split('+').map(rational).collect::<Option<_>>()?;
        let z = rational(b)?;
        if v.len() >= 2 {
            match rule(&if v.len() == 2 { vec![v[0].clone(), v[1].clone(), &(&v[1] + &v[1]) - &v[0]] } else { v.clone() })? {
                Rule::Arithmetic(d) => return sum(v[0].clone(), d, z, t.to_string()),
                Rule::Geometric(q) if v.len() >= 3 && !q.is_one() => {
                    // The last term has to be one of them
                    let k = (0..5000).find(|k| &v[0] * &q.pow(*k) == z)?;
                    let s = (&(&z * &q) - &v[0]) / (&q - &Rat::one());
                    return Some(number_answer(t.to_string(), "Sum", &Expr::rat(s), "The formula for a geometric series").note(format!("There are {} terms, each {q} times the one before.", k + 1)));
                }
                r @ Rule::Polynomial(_) if v.len() >= 4 => {
                    let k = (1..100_000).find(|k| term(&v, &r, *k).is_some_and(|t| t >= z)).filter(|k| term(&v, &r, *k).as_ref() == Some(&z))?;
                    let s = (1..=k).fold(Rat::zero(), |s, j| s + term(&v, &r, j).unwrap_or(Rat::zero()));
                    return Some(number_answer(t.to_string(), "Sum", &Expr::rat(s), "The terms were added exactly").as_usual(format!("The dots are filled by the simplest rule: {}", describe(&v, &r).0)));
                }
                _ => return None,
            }
        }
    }
    // 1 + 1/2 + 1/4 + ... goes on for ever
    if let Some(a) = flat.strip_suffix("+...").or(flat.strip_suffix("+...to infinity")) {
        let a = ["sumofthegeometricseries", "sumofthegeometricprogression", "sumofthegeometricsequence", "sumoftheseries", "sumofgeometricseries", "sumof", "whatis"].iter().find_map(|p| a.to_lowercase().strip_prefix(p).map(str::to_string)).unwrap_or(a.to_string());
        let v: Vec<Rat> = a.split('+').map(rational).collect::<Option<_>>()?;
        if let (true, Some(Rule::Geometric(q))) = (v.len() >= 3, rule(&v)) {
            if q.abs() < Rat::one() {
                let s = &v[0] / &(&Rat::one() - &q);
                return Some(number_answer(format!("{} + ... without end", v.iter().map(|r| r.to_string()).collect::<Vec<_>>().join(" + ")), "Sum", &Expr::rat(s), "The formula for a geometric series: first term divided by 1 minus the ratio").as_usual(format!("The dots go on with the ratio {q}")));
            }
        }
        return None;
    }
    try_fit(t, &["(what|find) (is) (the) sum of (the) first * natural|positive|counting|whole|even|odd|square (numbers|integers) (integers|numbers)", "(what|find) (is) (the) sum of (all) (the) numbers|integers from * to *", "add (all) (the) (numbers|integers) from * to *"], |c| {
        if let [a, b] = c {
            let (a, b) = (rational(a)?, rational(b)?);
            return if a < b { sum(a.clone(), Rat::one(), b.clone(), format!("{a} + ... + {b}")) } else { None };
        }
        let n = Rat::from(natural_number(c[0]).filter(|n| !n.is_zero())?);
        let two = Rat::from(2);
        if has_word(t, &["square"]) {
            let s = &(&(&n * &(&n + &Rat::one())) * &(&(&two * &n) + &Rat::one())) / &Rat::from(6);
            return Some(number_answer(format!("1^2 + 2^2 + ... + {n}^2"), "Sum", &Expr::rat(s), "The formula n(n + 1)(2n + 1)/6"));
        }
        if has_word(t, &["even"]) {
            return sum(two.clone(), two.clone(), &two * &n, format!("sum of the first {n} even numbers"));
        }
        if has_word(t, &["odd"]) {
            return sum(Rat::one(), two.clone(), &(&two * &n) - &Rat::one(), format!("sum of the first {n} odd numbers"));
        }
        sum(Rat::one(), Rat::one(), n.clone(), format!("1 + 2 + ... + {n}"))
    })
}
/// "two hundred and five plus three" with digits in place of the number words
pub fn words_to_digits(t: &str) -> Option<String> {
    const POWERS: &[(&str, i64)] = &[("thousand", 1000), ("million", 1_000_000), ("billion", 1_000_000_000)];
    let value = |w: &str| SMALL.iter().position(|s| *s == w).map(|k| k as i64).or(TENS.iter().skip(2).position(|s| *s == w).map(|k| 10 * (k as i64 + 2)));
    let spaced = t.to_lowercase().replace('-', " ");
    let w: Vec<&str> = spaced.split_whitespace().collect();
    let mut out: Vec<String> = vec![];
    let mut found = false;
    let mut k = 0;
    while k < w.len() {
        let number = |w: &str| value(w).is_some() || w == "hundred" || POWERS.iter().any(|p| p.0 == w);
        if value(w[k]).is_none() {
            out.push(w[k].into());
            k += 1;
            continue;
        }
        let (mut sum, mut part, mut last) = (0i64, 0i64, 0i64);
        while k < w.len() {
            if let Some(v) = value(w[k]) {
                // "three four" is not one number, "sixty four" is
                if last != 0 && !(last == 100 || last >= 1000 || (20..100).contains(&last) && v < 10) {
                    break;
                }
                part += v;
                last = v.max(1);
            } else if w[k] == "hundred" && (1..10).contains(&part) {
                part *= 100;
                last = 100;
            } else if let Some(p) = POWERS.iter().find(|p| p.0 == w[k]) {
                sum += part * p.1;
                part = 0;
                last = p.1;
            } else if w[k] == "and" && last >= 100 && w.get(k + 1).is_some_and(|n| number(n)) {
            } else {
                break;
            }
            k += 1;
        }
        found = true;
        out.push((sum + part).to_string());
    }
    found.then(|| out.join(" "))
}
fn spelling(t: &str) -> Option<Found> {
    // two hundred and five, on its own
    if let Some(d) = words_to_digits(t.trim_start_matches("what is ")).filter(|d| d.chars().all(|c| c.is_ascii_digit())) {
        let n = Rat::parse(&d)?;
        return Some(number_answer(t.trim_start_matches("what is ").into(), "In digits", &Expr::rat(n), "Read as an English number word"));
    }
    if let Some(f) = try_fit(t, &["(write|spell|what|how) (is|do) (you) (spell|write) (out) (the) (number) * in|as|using|with (english) words", "spell (out) (the) (number) *"], |c| {
        let n = natural_number(c[0])?.to_i64().filter(|n| *n < 1_000_000_000_000_000)?;
        Some(words_answer(format!("{n} in words"), "In words", spelled(n), "Built from the usual English number words"))
    }) {
        return Some(f);
    }
    None
}
fn arrangements(t: &str) -> Option<Found> {
    try_fit(t, &["(in) how many (different|distinct) ways (are|can) (there) (you|i|we) (to|be) arrange|rearrange|arranged|order|permute (the) (letters) (of|in) (the) (word) *", "how many arrangements|anagrams|permutations (are) (there) (does) (of|in) (the) (letters) (of|in) (the) (word) * (have)", "(number) (of) anagrams of *", "(in) how many (different|distinct) ways can (the) (letters) (of|in) (the) (word) * be arranged|rearranged", "how many (different|distinct) words (are|can) (there) (be) (made|formed) (from|of|with|out-of) (all) (the) letters of|in (the) (word) *", "how many (different|distinct) words can (be) (you|i|we) make|form|made|formed from|of|with|out-of all (the) letters of|in (the) (word) *"], |c| {
        let w = c[0].trim_matches(['"', '\'']);
        if w.len() < 2 || !w.chars().all(|c| c.is_ascii_alphabetic()) || w.len() > 40 {
            return None;
        }
        let w = w.to_uppercase();
        let mut n: Vec<(char, u64)> = vec![];
        for c in w.chars() {
            match n.iter_mut().find(|x| x.0 == c) {
                Some(x) => x.1 += 1,
                None => n.push((c, 1)),
            }
        }
        let same = n.iter().fold(int(1), |p, x| p * Int::factorial(x.1));
        let v = Int::factorial(w.len() as u64) / same;
        let below: Vec<String> = n.iter().filter(|x| x.1 > 1).map(|x| format!("{}!", x.1)).collect();
        let sum = if below.is_empty() { format!("{}! = {v}", w.len()) } else { format!("{}!/({}) = {v}", w.len(), below.join("*")) };
        let mut p = number_answer(format!("different arrangements of the letters of {w}"), "Arrangements", &Expr::int(v), "Counted exactly: all orders, divided by the orders of equal letters");
        p = p.steps(vec![Step::words(format!("{} letters: {}", w.len(), n.iter().map(|x| format!("{} times {}", x.1, x.0)).collect::<Vec<_>>().join(", "))), Step::new("Divide the orders of all letters by the orders of equal ones", sum)]);
        Some(p)
    })
}
/// The number that gives 1 with a, modulo m, by Euclid's algorithm.
pub fn inverse(a: &Int, m: &Int) -> Option<Found> {
    if a.is_neg() || *m < int(2) {
        return None;
    }
    let read = format!("inverse of {a} modulo {m}");
    let (mut r, mut s) = ((m.clone(), a.divrem(m).1), (int(0), int(1)));
    while !r.1.is_zero() {
        let (q, rest) = r.0.divrem(&r.1);
        r = (r.1, rest);
        s = (s.1.clone(), s.0 - &q * &s.1);
    }
    if r.0 != int(1) {
        return Some(words_answer(read, "Inverse", format!("none: {a} and {m} share the factor {}", r.0), "Only numbers without a common factor with the modulus have an inverse"));
    }
    let v = if s.0.is_neg() { s.0 + m.clone() } else { s.0 };
    let p = a * &v;
    Some(number_answer(read, "Inverse", &Expr::from(v.clone()), "Euclid's algorithm, checked by multiplying").steps(vec![Step::new("Check", format!("{a}*{v} = {p}, which leaves the remainder 1 after division by {m}"))]))
}
pub fn read(t: &str, brain: &mut dyn Brain) -> Reply {
    if let Some(r) = roman(t) {
        return Some(r);
    }
    if let Some(r) = digits(t, brain) {
        return Some(r);
    }
    if let Some(r) = progression(t) {
        return Some(r);
    }
    if let Some(f) = clock_sum(t).or_else(|| dice(t)).or_else(|| in_proportion(t)) {
        return Some(Ok(f));
    }
    let f = bases(t).or_else(|| named(t)).or_else(|| rounding(t)).or_else(|| forms(t)).or_else(|| measures(t)).or_else(|| sharing(t)).or_else(|| factors(t)).or_else(|| primes(t)).or_else(|| long_division(t)).or_else(|| comparing(t)).or_else(|| arrangements(t)).or_else(|| spelling(t));
    match f {
        Some(f) => Some(Ok(f)),
        None => sequences(t),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn say(t: &str) -> String {
        match read(t, &mut quod_bridge::session()) {
            Some(Ok(f)) => f.answer.unwrap().lines[0].text.clone(),
            Some(Err(m)) => format!("! {m}"),
            None => "-".into(),
        }
    }
    #[test]
    fn written_in_other_ways() {
        for (q, a) in [
            ("255 in binary", "11111111"),
            ("convert 1011 from binary to decimal", "11"),
            ("0xff in decimal", "255"),
            ("ff in decimal", "255"),
            ("2024 in roman numerals", "MMXXIV"),
            ("what is MCMXCIV in numbers", "1994"),
            ("0.375 as a fraction", "3/8"),
            ("0.333... as a fraction", "1/3"),
            ("0.1(6) as a fraction", "1/6"),
            ("1/7 as a decimal", "0.(142857)"),
            ("3/8 as a percentage", "37.5%"),
            ("17/5 as a mixed number", "3 2/5"),
            ("0.00045 in scientific notation", "4.5 × 10^-4"),
            ("123000 in standard form", "1.23 × 10^5"),
            ("round 3.14159 to 2 decimals", "3.14"),
            ("round 2.5 to the nearest whole number", "3"),
            ("round 1234 to 3 significant figures", "1230"),
            ("0.004567 to 2 significant figures", "0.0046"),
            ("round 2.499 to 1 decimal place", "2.5"),
            ("1021 in words", "one thousand and twenty-one"),
        ] {
            assert_eq!(say(q), a, "{q}");
        }
    }
    #[test]
    fn counted_and_compared() {
        for (q, a) in [
            ("number of digits of 2^1000", "302"),
            ("last digit of 7^100", "1"),
            ("last two digits of 3^1000", "01"),
            ("is 1/3 = 0.333", "No: 1/3 > 0.333"),
            ("which is bigger 3/4 or 2/3", "3/4 > 2/3"),
            ("is 91 divisible by 7", "Yes: 91 = 7 * 13"),
            ("lcm 4 6", "12"),
            ("gcd(48, 36)", "12"),
            ("factors of 36", "1, 2, 3, 4, 6, 9, 12, 18, 36"),
            ("how many factors does 360 have", "24"),
            ("the 100th prime", "541"),
            ("primes between 10 and 30", "11, 13, 17, 19, 23, 29"),
            ("5 feet 7 inches in cm", "170.18 cm"),
            ("5'7\" in cm", "170.18 cm"),
            ("170 cm in feet and inches", "about 5 feet 6.93 inches"),
            ("how many ways to arrange MISSISSIPPI", "34650"),
            ("2, 5, 8, 11 next term", "14"),
            ("what comes next in 1, 1, 2, 3, 5, 8", "13"),
            ("nth term of 1, 4, 9, 16", "n^2"),
            ("1+2+3+...+100", "5050"),
            ("order from least to greatest 1/2, 0.3, 2/3", "0.3, 1/2, 2/3"),
            ("1234 divided by 7 with remainder", "176 remainder 2"),
        ] {
            assert_eq!(say(q), a, "{q}");
        }
    }
}
