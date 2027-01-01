//! Numbers as people and machines write them: bases, words, Roman and other numerals.
use crate::read::{self, LARGE, SMALL, TENS};
use crate::round::{fixed, plain};
use quod_area::{say, unit, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::{Int, Rat};

pub fn text(t: impl Into<String>) -> R {
    Ok(Out::Done(Expr::str(t)))
}
/// Rules, which the page shows as one line each.
pub fn rows(v: Vec<(String, Expr)>) -> R {
    Ok(Out::Done(Expr::list(v.into_iter().map(|(n, e)| Expr::call("Rule", vec![Expr::str(n), e])).collect())))
}
fn small(e: &Expr) -> u32 {
    e.as_i64().unwrap_or(10) as u32
}
/// An argument that has to be a fraction, for what makes no sense for Sqrt[2].
pub fn rational(cx: &Cx, e: &Expr) -> R<Rat> {
    match e.as_rat().or_else(|| e.as_real().and_then(|x| Rat::parse(&format!("{x}")))) {
        Some(r) => Ok(r),
        None => cx.refuse(No::Unsupported, say!("{x} goes on for ever without a rule. Round it first, for example to 10 places", x = e)),
    }
}

// ---------- bases ----------
fn int_in(n: &Int, b: u32) -> String {
    let (mut n, base, mut v) = (n.abs(), Int::from(b as i64), vec![]);
    while !n.is_zero() || v.is_empty() {
        let (q, r) = n.divrem(&base);
        v.push(char::from_digit(r.to_i64().unwrap_or(0) as u32, b).unwrap_or('?').to_ascii_uppercase());
        n = q;
    }
    v.iter().rev().collect()
}
/// How many digits behind the point are looked at for a period.
const LONG: usize = 400;
/// With the digits that repeat in brackets; `None` if the period is longer than [`LONG`].
fn rat_in(r: &Rat, b: u32) -> Option<String> {
    let sign = if r.is_neg() { "-" } else { "" };
    let (whole, mut rest) = r.abs().num().divrem(r.den());
    let mut out = format!("{sign}{}", int_in(&whole, b));
    let (mut seen, mut d): (Vec<Int>, String) = (vec![], String::new());
    while !rest.is_zero() {
        if let Some(k) = seen.iter().position(|s| *s == rest) {
            return Some(format!("{out}.{}({})", &d[..k], &d[k..]));
        }
        if seen.len() == LONG {
            return None;
        }
        let (q, next) = (&rest * &Int::from(b as i64)).divrem(r.den());
        seen.push(std::mem::replace(&mut rest, next));
        d += &int_in(&q, b);
    }
    if !d.is_empty() {
        out = format!("{out}.{d}");
    }
    Some(out)
}
fn into_base(cx: &mut Cx, r: &Rat, b: u32) -> R {
    cx.spend(40 * (r.num().bits() + r.den().bits()) as u64 * (1 + (r.num().bits() + LONG) as u64 / 64))?;
    let Some(t) = rat_in(r, b) else {
        return cx.refuse(No::Unsupported, say!("In base {b} the digits of this number repeat only after more than {n} places", b = b as i64, n = LONG));
    };
    if t.contains('(') {
        cx.note("The digits in brackets repeat for ever");
    }
    if r.is_neg() && b == 2 {
        cx.note("With a minus sign, as on paper. How a computer stores it is another question: ask for it in 8 bit two's complement");
    }
    if cx.explains() && r.is_int() && b != 10 && r.num().bits() <= 24 {
        // 255 = 15*16 + 15
        let (mut n, base) = (r.num().abs(), Int::from(b as i64));
        while !n.is_zero() {
            let (q, d) = n.divrem(&base);
            let made = Expr::call("Plus", vec![Expr::call("Times", vec![Expr::int(q.clone()), Expr::from(b as i64)]), Expr::int(d)]);
            cx.step("DivideByBase", Expr::int(n), made);
            n = q;
        }
    }
    text(t)
}
pub fn in_base(cx: &mut Cx, a: &[Expr]) -> R {
    let r = rational(cx, &a[0])?;
    into_base(cx, &r, small(&a[1]))
}
pub fn in_bases(cx: &mut Cx, a: &[Expr]) -> R {
    let r = rational(cx, &a[0])?;
    let mut v = vec![];
    for b in a[1].args() {
        if !read::is_base(b) { return cx.refuse(No::Input, say!("A base is a whole number from 2 to 36")) }
        let n = small(b);
        let name = match n { 2 => "binary".to_string(), 8 => "octal".into(), 10 => "decimal".into(), 16 => "hexadecimal".into(), n => format!("base {n}") };
        let Out::Done(t) = into_base(cx, &r, n)? else { return Ok(Out::Same) };
        v.push(Expr::call("Rule", vec![Expr::str(&name), t]));
    }
    Ok(Out::Done(Expr::list(v)))
}
fn number_from(cx: &mut Cx, t: &Expr, b: u32) -> R<Rat> {
    let t = t.as_str().unwrap_or("");
    cx.spend((t.len() * t.len()) as u64 / 8 + 100)?;
    match read::from_base(t, b) {
        Some(r) => Ok(r),
        None => match t.chars().find(|c| c.is_alphanumeric() && c.to_digit(b).is_none()) {
            Some(c) => cx.refuse(No::Undefined, say!("The digit {c} does not exist in base {b}", c = c.to_string(), b = b as i64)),
            None => cx.refuse(No::Input, say!("\u{201c}{t}\u{201d} is no number in base {b}", t, b = b as i64)),
        },
    }
}
pub fn from_base(cx: &mut Cx, a: &[Expr]) -> R {
    let b = small(&a[1]);
    let r = number_from(cx, &a[0], b)?;
    let d: Vec<char> = a[0].as_str().unwrap_or("").chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    if r.is_int() && !r.is_neg() && (2..=16).contains(&d.len()) && b != 10 && !a[0].as_str().unwrap_or("").starts_with("0") {
        let sum: Vec<String> = d.iter().enumerate().filter(|(_, c)| **c != '0').map(|(k, c)| format!("{}×{}", c.to_digit(36).unwrap_or(0), Int::from(b as i64).pow((d.len() - 1 - k) as u64))).collect();
        cx.note(say!("Each digit counts a power of {b}: {sum}", b = b as i64, sum = sum.join(" + ")));
    }
    Ok(Out::Done(Expr::rat(r)))
}
pub fn change_base(cx: &mut Cx, a: &[Expr]) -> R {
    let r = number_from(cx, &a[0], small(&a[1]))?;
    if small(&a[2]) != 10 && small(&a[1]) != 10 {
        cx.note(say!("In decimal it is {n}", n = Expr::rat(r.clone())));
    }
    into_base(cx, &r, small(&a[2]))
}
pub fn binary_sum(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].as_str().unwrap_or("");
    cx.spend((t.len() * t.len()) as u64 + 100)?;
    // Products first: the sum of what stands between the signs
    let (mut sum, mut from, mut sign) = (Rat::zero(), 0, false);
    for (k, c) in t.char_indices().chain([(t.len(), '+')]).filter(|c| matches!(c.1, '+' | '-')) {
        let Some(p) = t[from..k].split('*').map(|p| read::from_base(p.trim(), 2)).collect::<Option<Vec<_>>>() else { return cx.refuse(No::Input, "Only the digits 0 and 1 and the signs +, - and * can stand here") };
        let p = p.iter().fold(Rat::one(), |a, b| &a * b);
        sum = if sign { sum - p } else { sum + p };
        (from, sign) = (k + 1, c == '-');
    }
    cx.note(say!("In decimal it is {n}", n = Expr::rat(sum.clone())));
    match rat_in(&sum, 2) { Some(t) => text(t), None => Ok(Out::Same) }
}
/// `1111 base 2` can be fifteen, or a thousand one hundred and eleven written in base 2.
pub fn either_base(cx: &mut Cx, a: &[Expr]) -> R {
    let (t, b) = (a[0].as_str().unwrap_or(""), small(&a[1]));
    let mut v = vec![];
    let mut add = |what: String, e: Expr| v.push(Expr::call("Rule", vec![Expr::str(what), e]));
    if let Some(r) = read::from_base(t, b) { add(format!("{t} as digits in base {b}"), Expr::rat(r)) }
    if let Some(s) = read::from_base(t, 10).and_then(|r| rat_in(&r, b)) { add(format!("{t} written in base {b}"), Expr::str(s)) }
    if v.is_empty() { number_from(cx, &a[0], b)?; }
    Ok(Out::Done(Expr::list(v)))
}
pub fn unprefixed(cx: &mut Cx, a: &[Expr]) -> R {
    match read::figure(a[0].as_str().unwrap_or("")) { Some(e) => Ok(Out::Done(e)), None => cx.refuse(No::Input, "A number with its base in front begins with 0x, 0b or 0o") }
}

// ---------- words ----------
/// Below 1000. British English says "and" before the last two digits.
fn group(n: usize, and: bool) -> String {
    let low = |n: usize| if n < 20 { SMALL[n].to_string() } else if n.is_multiple_of(10) { TENS[n / 10].into() } else { format!("{}-{}", TENS[n / 10], SMALL[n % 10]) };
    match (n / 100, n % 100) { (0, n) => low(n), (h, 0) => format!("{} hundred", SMALL[h]), (h, n) => format!("{} hundred {}{}", SMALL[h], if and { "and " } else { "" }, low(n)) }
}
/// `long`: a new name for every million times more, as English once had and most of Europe still has.
pub fn spell(n: &Int, and: bool, long: bool) -> Option<String> {
    if n.is_neg() {
        return spell(&n.abs(), and, long).map(|t| format!("minus {t}"));
    }
    if let Some(k) = n.to_u64().filter(|n| *n < 1000) {
        return Some(group(k as usize, and));
    }
    let size = if long { 1_000_000 } else { 1000 };
    let (mut n, mut parts, mut k) = (n.clone(), vec![], 0);
    while !n.is_zero() {
        let (q, r) = n.divrem(&Int::from(size));
        let r = r.to_u64()? as usize;
        let name = match k { 0 => "", k if long => LARGE.get(k)?, k => LARGE.get(k - 1)? };
        if r > 0 {
            let t = if r < 1000 { group(r, and) } else { spell(&Int::from(r), and, false)? };
            // "one thousand and five"
            let t = if k == 0 && r < 100 && and && !q.is_zero() { format!("and {t}") } else { t };
            parts.push(if name.is_empty() { t } else { format!("{t} {name}") });
        }
        n = q;
        k += 1;
    }
    parts.reverse();
    Some(parts.join(" "))
}
pub fn ordinal(n: &Int, and: bool) -> Option<String> {
    let t = spell(n, and, false)?;
    let k = t.rfind([' ', '-']).map_or(0, |k| k + 1);
    let last = match &t[k..] {
        "one" => "first".into(), "two" => "second".into(), "three" => "third".into(), "five" => "fifth".into(), "eight" => "eighth".into(), "nine" => "ninth".into(), "twelve" => "twelfth".into(),
        w => w.strip_suffix('y').map_or(format!("{w}th"), |w| format!("{w}ieth")),
    };
    Some(format!("{}{last}", &t[..k]))
}
fn british(e: &Expr) -> bool {
    e.as_str() == Some("British")
}
fn too_large<T>(cx: &Cx) -> R<T> {
    cx.refuse(No::Unsupported, "Names in common use end at a vigintillion, 10^63. Larger numbers are better written with a power of ten")
}
pub fn name(cx: &mut Cx, a: &[Expr]) -> R {
    let (r, and) = (rational(cx, &a[0])?, british(&a[1]));
    let long = a[2].as_str() == Some("Long");
    cx.spend(1000 + r.num().bits() as u64)?;
    let Some(t) = (if r.is_int() { spell(r.num(), and, long) } else { fraction(&r, and, long) }) else { return if r.is_int() || plain(&r).is_some() { too_large(cx) } else { cx.refuse(No::Unsupported, "Fractions have names here up to a denominator of 100") } };
    if and && t.contains(" and ") && r.is_int() {
        cx.note("In American English the word \u{201c}and\u{201d} is left out");
    }
    if r.abs() >= Rat::from(1_000_000_000) {
        cx.note(if long { "By the long scale, where a billion is a million millions" } else { "By the short scale, where a billion is a thousand millions. Most languages of Europe have other names from there on" });
    }
    text(t)
}
/// "three quarters", "three point one four", and both where both are usual.
fn fraction(r: &Rat, and: bool, long: bool) -> Option<String> {
    let sign = if r.is_neg() { "minus " } else { "" };
    let point = plain(&r.abs()).filter(|t| t.len() < 60).and_then(|t| {
        let (w, d) = t.split_once('.')?;
        Some(format!("{} point {}", spell(&Int::parse(w)?, and, long)?, d.bytes().map(|b| SMALL[(b - b'0') as usize]).collect::<Vec<_>>().join(" ")))
    });
    let (whole, rest) = r.abs().num().divrem(r.den());
    let den = r.den().to_u64().filter(|d| *d <= 100);
    let part = den.and_then(|d| {
        let one = rest.is_one();
        let name = match d { 2 => "half".into(), 4 => "quarter".into(), d => ordinal(&Int::from(d), and)? };
        let part = format!("{} {}{}", spell(&rest, and, false)?, if d == 2 && !one { "halve" } else { &name }, if one { "" } else { "s" });
        Some(if whole.is_zero() { part } else { format!("{} and {}", spell(&whole, and, long)?, if d == 2 { "a half".into() } else { part }) })
    });
    match (part, point) {
        (Some(a), Some(b)) if den.is_some_and(|d| d <= 10) => Some(format!("{sign}{b}, or {sign}{a}")),
        (_, Some(b)) => Some(format!("{sign}{b}")),
        (a, None) => a.map(|a| format!("{sign}{a}")),
    }
}
pub fn ordinal_name(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(n) = a[0].as_int().filter(|n| !n.is_neg()) else { return cx.refuse(No::Input, "Only whole numbers from 0 on have an ordinal") };
    let end = match (n % &Int::from(100)).to_i64().unwrap_or(0) { 11..=13 => "th", k => match k % 10 { 1 => "st", 2 => "nd", 3 => "rd", _ => "th" } };
    cx.note(say!("With digits: {t}", t = format!("{n}{end}")));
    let and = british(&a[1]);
    match ordinal(n, and) { Some(t) => text(t), None => too_large(cx) }
}
pub fn from_words(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].as_str().unwrap_or("");
    let Some(r) = read::spoken(t) else { return cx.refuse(No::Input, say!("\u{201c}{t}\u{201d} is no number in English words. This is one: two hundred and five", t)) };
    if t.to_lowercase().contains("illion") && r.abs() >= Rat::from(1_000_000_000) {
        cx.note("By the short scale, where a billion is 10^9. In older British books, and in most languages of Europe, the word means 10^12");
    }
    Ok(Out::Done(Expr::rat(r)))
}
pub fn zeros(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(z) = read::zeros(a[0].as_str().unwrap_or("")) else { return cx.refuse(No::Unsupported, "This name of a number is not known here. Known are those from ten to a vigintillion, a centillion and a googol") };
    cx.note(say!("It is 1 and {z} zeros, 10^{z}", z = z as i64));
    if z > 6 && z != 100 {
        cx.note("By the short scale, which English has today");
    }
    Ok(Out::Done(Expr::from(z as i64)))
}
/// For cheques: 123.45 USD in words.
pub fn money(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, u) = match a[0].args_of("Quantity") { Some([v, u]) => (rational(cx, v)?, u.as_str().unwrap_or("")), _ => return cx.refuse(No::Input, "This needs an amount of money, such as $123.45") };
    let (one, many, cent, cents) = match u { "$" | "USD" | "CAD" | "AUD" => ("dollar", "dollars", "cent", "cents"), "EUR" => ("euro", "euros", "cent", "cents"), "GBP" => ("pound", "pounds", "penny", "pence"), _ => return cx.refuse(No::Unsupported, "Amounts in words are known for dollars, euros and pounds") };
    let hundredths = v.abs() * Rat::from(100);
    if !hundredths.is_int() {
        return cx.refuse(No::Input, say!("This is not a whole number of {cents}", cents));
    }
    let (w, c) = hundredths.num().divrem(&Int::from(100));
    let and = british(&a[1]);
    let Some(t) = spell(&w, and, false) else { return too_large(cx) };
    let c = c.to_i64().unwrap_or(0) as usize;
    let mut out = format!("{}{t} {}", if v.is_neg() { "minus " } else { "" }, if w.is_one() { one } else { many });
    if c > 0 {
        out += &format!(" and {} {}", group(c, and), if c == 1 { cent } else { cents });
    }
    cx.note(say!("On a cheque in the United States: {t}", t = format!("{} and {c:02}/100 {many}", spell(&w, false, false).unwrap_or_default())));
    text(out)
}

const MONEY: [(&str, &str, usize, &[&str]); 4] = [("dollars", "$", 2, &["dollar", "usd", "$", "us dollars"]), ("euros", "\u{20ac}", 2, &["euro", "eur", "\u{20ac}"]), ("pounds", "\u{a3}", 2, &["pound", "gbp", "\u{a3}", "pounds sterling"]), ("yen", "\u{a5}", 0, &["jpy", "\u{a5}"])];
/// Name, sign and how many digits its coins need.
pub fn money_name(t: &str) -> Option<&'static (&'static str, &'static str, usize, &'static [&'static str])> {
    let t = quod_area::fold(t.trim());
    MONEY.iter().find(|m| m.0 == t || m.3.contains(&t.as_str()))
}
pub fn money_text(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, m) = (rational(cx, &a[0])?, a[1].as_str().and_then(money_name).unwrap_or(&MONEY[0]));
    let coins = x.abs() * Rat::from(10i64.pow(m.2 as u32));
    let n = (&coins + &Rat::frac(1, 2)).floor();
    if !coins.is_int() {
        cx.note("Rounded to the smallest coin");
    }
    let t = format!("{:0>w$}", n.to_string(), w = m.2 + 1);
    let (whole, cents) = t.split_at(t.len() - m.2);
    let whole: String = whole.char_indices().flat_map(|(k, c)| (k > 0 && (whole.len() - k) % 3 == 0).then_some(',').into_iter().chain([c])).collect();
    text(format!("{}{}{whole}{}{cents}", if x.is_neg() && !n.is_zero() { "-" } else { "" }, m.1, if m.2 > 0 { "." } else { "" }))
}
/// `BaseForm[255, 16]` is shown as ff with a small 16.
pub fn is_based(e: &Expr) -> bool {
    matches!(e.args(), [n, b] if n.as_int().is_some_and(|n| n.bits() < 10_000) && b.as_i64().is_some_and(|b| (2..=36).contains(&b)))
}
pub fn based(e: &Expr) -> String {
    let [n, b] = e.args() else { return e.to_string() };
    let (Some(n), Some(base)) = (n.as_int(), b.as_i64()) else { return e.to_string() };
    let (mut left, mut d) = (n.abs(), vec![]);
    while d.is_empty() || !left.is_zero() {
        let (q, r) = left.divrem(&Int::from(base));
        d.push(r.to_i64().and_then(|r| char::from_digit(r as u32, base as u32)).unwrap_or('?'));
        left = q;
    }
    let low = |t: String| t.chars().filter_map(|c| char::from_u32(0x2080 + c.to_digit(10)?)).collect::<String>();
    format!("{}{}{}", if n.is_neg() { "-" } else { "" }, d.iter().rev().collect::<String>(), low(base.to_string()))
}
// ---------- Roman ----------
const ROMAN: [(i64, &str); 13] = [(1000, "M"), (900, "CM"), (500, "D"), (400, "CD"), (100, "C"), (90, "XC"), (50, "L"), (40, "XL"), (10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")];
fn to_roman(mut n: i64) -> String {
    let mut s = String::new();
    for (v, t) in ROMAN {
        while n >= v {
            s += t;
            n -= v;
        }
    }
    s
}
/// 4000 and more in the usual letters, the thousands with a line above.
pub fn roman(cx: &mut Cx, a: &[Expr]) -> R {
    match a[0].as_i64() {
        Some(0) => cx.refuse(No::Undefined, "There is no Roman numeral for 0: the Romans had only a word for it, nulla"),
        Some(n @ 1..=3999) => text(to_roman(n)),
        Some(n @ 4000..=3_999_999) => {
            cx.note("A line above a letter makes it a thousand times as much. Without lines the numerals end at 3999, MMMCMXCIX");
            text(to_roman(n / 1000).chars().flat_map(|c| [c, '\u{305}']).collect::<String>() + &to_roman(n % 1000))
        }
        _ => cx.refuse(No::Undefined, "Roman numerals are for whole numbers from 1 on, and here up to 3999999"),
    }
}
/// Up to 500 lines; a table from 1 to 3999 is nothing to look at.
pub fn roman_table(cx: &mut Cx, a: &[Expr]) -> R {
    match (a[0].as_i64(), a[1].as_i64()) {
        (Some(x @ 1..=3999), Some(y @ 1..=3999)) if x <= y && y - x < 500 => Ok(Out::Done(Expr::list((x..=y).map(|n| Expr::call("Rule", vec![Expr::from(n), Expr::str(to_roman(n))])).collect()))),
        _ => cx.refuse(No::Input, "This table goes from 1 to 3999, upwards, with at most 500 numbers at once"),
    }
}
/// What stands behind the numeral: `XIV = 14`
pub fn roman_value(e: &Expr) -> String {
    let t = inside(e);
    parts(&t.to_uppercase()).map_or(t.clone(), |v| format!("{t} = {}", v.iter().map(|p| p.1).sum::<i64>()))
}
/// What somebody meant who did not know the rules: a smaller sign in front of a larger one is taken away. None where two
/// of them stand in front.
fn meant(t: &str) -> Option<i64> {
    let v: Vec<i64> = t.chars().map(|c| ROMAN.iter().find(|r| r.1.starts_with(c) && r.1.len() == 1).map(|r| r.0)).collect::<Option<_>>()?;
    let less = |k: usize| v.get(k + 1).is_some_and(|n| v[k] < *n);
    (0..v.len()).all(|k| !less(k) || k == 0 || v[k - 1] > v[k]).then(|| (0..v.len()).map(|k| if less(k) { -v[k] } else { v[k] }).sum())
}
pub fn is_roman(t: &str) -> bool {
    parts(t).map(|v| v.iter().map(|p| p.1).sum::<i64>()).is_some_and(|n| (1..4000).contains(&n) && to_roman(n) == t)
}
pub fn inside(e: &Expr) -> String {
    e.args().first().and_then(Expr::as_str).unwrap_or("").into()
}
pub fn roman_date(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].as_str().unwrap_or("");
    if t.contains(':') {
        return cx.refuse(No::Input, "Roman numerals are used for a day and not a time with minutes");
    }
    match t.split(['-', '/', '.']).map(|p| p.parse().ok().filter(|n| (1..4000).contains(n)).map(to_roman)).collect::<Option<Vec<_>>>() { Some(v) => text(v.join(".")), None => cx.refuse(No::Undefined, "Each part of the date has to lie between 1 and 3999") }
}
pub fn reversed(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].to_string();
    let (sign, d) = t.strip_prefix('-').map_or(("", t.as_str()), |d| ("-", d));
    cx.spend(d.len() as u64)?;
    let back: String = d.chars().rev().collect();
    if back.starts_with('0') && d != "0" { cx.note(say!("Written backwards it is {back}. Zeros in front do not count", back = back.clone())) }
    match Int::parse(&format!("{sign}{back}")) { Some(n) => Ok(Out::Done(Expr::int(n))), None => Ok(Out::Same) }
}
fn from_cards(cx: &mut Cx, e: &Expr, down: bool) -> R {
    let mut d: Vec<i64> = e.args().iter().filter_map(Expr::as_i64).collect();
    d.sort();
    if down {
        d.reverse();
    } else if let Some(k) = d.iter().position(|d| *d > 0).filter(|k| *k > 0) {
        d.swap(0, k);
        cx.note("A number does not begin with 0, so the smallest other digit stands in front");
    }
    cx.note("Each digit is used once");
    match Int::parse(&d.iter().map(i64::to_string).collect::<String>()) { Some(n) => Ok(Out::Done(Expr::int(n))), None => Ok(Out::Same) }
}
pub fn largest_from(cx: &mut Cx, a: &[Expr]) -> R {
    from_cards(cx, &a[0], true)
}
pub fn smallest_from(cx: &mut Cx, a: &[Expr]) -> R {
    from_cards(cx, &a[0], false)
}
pub fn names_in(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(z), Some(n)) = (read::zeros(a[0].as_str().unwrap_or("")), a[1].as_rat()) else { return cx.refuse(No::Input, "This needs a name such as hundred, and a whole number") };
    let q = n * Rat::from(10).pow(-(z as i64));
    if !q.is_int() { cx.note(say!("Whole ones: {n}", n = Expr::int(q.floor()))) }
    if z > 6 && z != 7 { cx.note("By the short scale, which English has today") }
    Ok(Out::Done(Expr::rat(q)))
}
pub fn parts_in(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(k), Some(x)) = (read::part(a[0].as_str().unwrap_or("")), a[1].as_rat()) else { return cx.refuse(No::Input, "This needs a number such as 3 1/2") };
    Ok(Out::Done(Expr::rat(x * Rat::from(k))))
}
pub fn zeros_in(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].to_string();
    let (all, end) = (t.bytes().filter(|b| *b == b'0').count(), t.len() - t.trim_end_matches('0').len());
    if all != end {
        cx.note(say!("{end} of them stand at the end", end = end as i64));
    }
    Ok(Out::Done(Expr::from(all as i64)))
}
/// The value of each sign and pair, by which a numeral is read.
fn parts(t: &str) -> Option<Vec<(&'static str, i64)>> {
    let (mut rest, mut v) = (t, vec![]);
    while !rest.is_empty() {
        let (n, w) = ROMAN.iter().find(|r| rest.starts_with(r.1))?;
        v.push((*w, *n));
        rest = &rest[w.len()..];
    }
    Some(v)
}
pub fn from_roman(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].as_str().unwrap_or("").trim().to_uppercase();
    let Some(v) = parts(&t).filter(|v| !v.is_empty() && v.len() < 40) else { return cx.refuse(No::Input, "Roman numerals have only the letters I, V, X, L, C, D and M") };
    let n = v.iter().map(|p| p.1).sum();
    if n > 3999 || to_roman(n) != t {
        return cx.refuse(No::Input, match meant(&t) {
            _ if n > 3999 => say!("{t} has more than three M. The usual numerals end at 3999", t),
            Some(n) => say!("{t} is not written by the rules. If it is meant as {n}, that is {right}", t, n, right = to_roman(n)),
            None => say!("{t} is not written by the rules, and it does not say which number is meant", t),
        });
    }
    if v.len() > 1 {
        cx.note(say!("{sum}", sum = v.iter().map(|p| format!("{} = {}", p.0, p.1)).collect::<Vec<_>>().join(", ")));
    }
    Ok(Out::Done(Expr::from(n)))
}

// ---------- other peoples ----------
/// Ten signs in the place of 0 to 9, by the sign for 0. They follow each other in Unicode.
const DIGITS: &[(&str, char)] = &[("arabic", '٠'), ("eastern arabic", '٠'), ("arabic-indic", '٠'), ("persian", '۰'), ("urdu", '۰'), ("hindi", '०'), ("devanagari", '०'), ("marathi", '०'), ("nepali", '०'), ("bengali", '০'), ("punjabi", '੦'), ("gurmukhi", '੦'), ("gujarati", '૦'),
    ("odia", '୦'), ("tamil", '௦'), ("telugu", '౦'), ("kannada", '೦'), ("malayalam", '൦'), ("thai", '๐'), ("lao", '໐'), ("tibetan", '༠'), ("burmese", '၀'), ("khmer", '០'), ("mongolian", '᠐')];
const OTHER: &[&str] = &["chinese", "japanese", "greek", "hebrew", "egyptian", "mayan", "maya"];
pub fn system(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase();
    let t = t.strip_prefix("ancient ").unwrap_or(&t);
    (OTHER.contains(&t) || DIGITS.iter().any(|d| d.0 == t)).then(|| Expr::str(t))
}
pub fn is_system(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| system(t).is_some())
}
/// 2024 is 二千二十四: no sign for an empty place, and no 一 in front of 十, 百 and 千, except in 一千万 and the like.
fn japanese(n: u64) -> String {
    const D: [&str; 10] = ["", "一", "二", "三", "四", "五", "六", "七", "八", "九"];
    let four = |g: u64, more: bool| [(1000, "千"), (100, "百"), (10, "十"), (1, "")].iter().map(|(v, u)| match g / v % 10 {
        0 => String::new(),
        1 if *v > 1 && !(more && g == 1000) => u.to_string(),
        d => format!("{}{u}", D[d as usize]),
    }).collect::<String>();
    let units = [(1_000_000_000_000, "兆"), (100_000_000, "億"), (10_000, "万"), (1, "")];
    if n == 0 { "零".into() } else { units.iter().map(|(v, u)| (n / v % 10_000, *u)).filter(|g| g.0 > 0).map(|(g, u)| four(g, !u.is_empty()) + u).collect() }
}
/// In groups of four digits. The Chinese of today say 万亿 for 10^12, where the Japanese say 兆.
fn groups(n: u64) -> String {
    const D: [char; 10] = ['零', '一', '二', '三', '四', '五', '六', '七', '八', '九'];
    let four = |n: u64| {
        let (mut s, mut gap) = (String::new(), false);
        for (v, u) in [(1000, "千"), (100, "百"), (10, "十"), (1, "")] {
            let d = n / v % 10;
            if d == 0 {
                gap = !s.is_empty();
            } else {
                if gap { s.push(D[0]) }
                gap = false;
                s.push(D[d as usize]);
                s += u;
            }
        }
        s
    };
    if n >= 1_000_000_000_000 {
        let low = n % 100_000_000;
        return format!("{}亿{}{}", groups(n / 100_000_000), if low > 0 && low < 10_000_000 { "零" } else { "" }, if low > 0 { groups(low) } else { String::new() });
    }
    if n == 0 {
        return D[0].into();
    }
    let (mut s, mut gap) = (String::new(), false);
    for (v, u) in [(100_000_000, "亿"), (10_000, "万"), (1, "")] {
        let g = n / v % 10_000;
        if g == 0 {
            gap |= !s.is_empty();
            continue;
        }
        if gap || !s.is_empty() && g < 1000 { s.push(D[0]) }
        gap = false;
        s += &four(g);
        s += u;
    }
    s
}
/// 15 is 十五 and not 一十五
fn chinese(n: u64) -> String {
    let s = groups(n);
    if s.starts_with("一十") { s[3..].into() } else { s }
}
fn greek(n: u64) -> String {
    const D: [[&str; 9]; 3] = [["α", "β", "γ", "δ", "ε", "ϛ", "ζ", "η", "θ"], ["ι", "κ", "λ", "μ", "ν", "ξ", "ο", "π", "ϟ"], ["ρ", "σ", "τ", "υ", "φ", "χ", "ψ", "ω", "ϡ"]];
    let one = |k: usize, d: u64| if d == 0 { "" } else { D[k][d as usize - 1] };
    let head = if n >= 1000 { format!("͵{}", one(0, n / 1000)) } else { String::new() };
    format!("{head}{}{}{}ʹ", one(2, n / 100 % 10), one(1, n / 10 % 10), one(0, n % 10))
}
fn hebrew(n: u64) -> String {
    const D: [[&str; 9]; 2] = [["א", "ב", "ג", "ד", "ה", "ו", "ז", "ח", "ט"], ["י", "כ", "ל", "מ", "נ", "ס", "ע", "פ", "צ"]];
    let mut s = "ת".repeat((n / 400) as usize);
    if n % 400 >= 100 {
        s += ["ק", "ר", "ש"][(n % 400 / 100) as usize - 1];
    }
    // 15 and 16 would begin to spell the name of God, and are written 9 + 6 and 9 + 7
    match n % 100 {
        15 => s += "טו",
        16 => s += "טז",
        r => {
            if r >= 10 { s += D[1][(r / 10) as usize - 1] }
            if r % 10 > 0 { s += D[0][(r % 10) as usize - 1] }
        }
    }
    let mut c: Vec<char> = s.chars().collect();
    if c.len() == 1 { c.push('׳') } else { c.insert(c.len() - 1, '״') }
    c.into_iter().collect()
}
pub fn numeral(cx: &mut Cx, a: &[Expr]) -> R {
    let s = a[1].as_str().unwrap_or("").to_lowercase();
    let s = s.strip_prefix("ancient ").unwrap_or(&s);
    let n = a[0].as_int().filter(|n| !n.is_neg()).and_then(Int::to_u64);
    if let Some(zero) = DIGITS.iter().find(|d| d.0 == s).map(|d| d.1) {
        let t: Option<String> = a[0].as_int().map(|n| n.to_string().chars().map(|c| c.to_digit(10).and_then(|d| char::from_u32(zero as u32 + d)).unwrap_or(c)).collect());
        if s == "arabic" {
            cx.note("These are the digits of the Arab East. The digits 0 to 9 are called Arabic too, and are used in most Arab countries of the West");
        }
        return text(t.unwrap_or_default());
    }
    let most = match s { "greek" => 9999, "hebrew" => 999, "egyptian" => 9_999_999, "mayan" | "maya" => 159_999, _ => 9_999_999_999_999_999 };
    let least = i64::from(!matches!(s, "chinese" | "japanese" | "mayan" | "maya"));
    let Some(n) = n.filter(|n| (least as u64..=most).contains(n)) else {
        return cx.refuse(No::Unsupported, say!("Numerals of this kind are written here from {least} to {most}", least, most = most as i64));
    };
    match s {
        "greek" => {
            cx.note("The Greek alphabet as numbers: α to θ are 1 to 9, ι to ϟ are 10 to 90, ρ to ϡ are 100 to 900, and a stroke below in front makes thousands");
            text(greek(n))
        }
        "hebrew" => text(hebrew(n)),
        "egyptian" => {
            cx.note("Each sign stands for a power of ten and is repeated: a stroke 1, a cattle hobble 10, a coil of rope 100, a lotus 1000, a finger 10000, a tadpole 100000, a god with raised arms 1000000");
            let signs = ['𓁨', '𓆐', '𓂭', '𓆼', '𓍢', '𓎆', '𓏺'];
            text(signs.iter().zip([1_000_000, 100_000, 10_000, 1000, 100, 10, 1]).map(|(c, v)| c.to_string().repeat((n / v % 10) as usize)).collect::<String>())
        }
        "mayan" | "maya" => {
            let (mut n, mut v) = (n, vec![]);
            while n > 0 || v.is_empty() {
                v.push(char::from_u32(0x1D2E0 + (n % 20) as u32).unwrap_or(' ').to_string());
                n /= 20;
            }
            cx.note("In base 20: a dot is 1, a bar 5, a shell 0. Here from left to right; the Maya wrote it from top to bottom");
            text(v.into_iter().rev().collect::<Vec<_>>().join(" "))
        }
        "japanese" => text(japanese(n)),
        _ => text(chinese(n)),
    }
}

// ---------- the parts of a number ----------
/// `4000 + 700 + 20 + 9`
pub fn expanded(cx: &mut Cx, a: &[Expr]) -> R {
    let v = values(cx, &a[0])?;
    text(if v.is_empty() { "0".into() } else { v.iter().map(|(d, k)| fixed(&(Rat::from(*d) * Rat::from(10).pow(*k)), (-k).max(0) as usize)).collect::<Vec<_>>().join(" + ") })
}
pub fn expand(cx: &mut Cx, a: &[Expr]) -> R {
    let r = rational(cx, &a[0])?;
    let v = values(cx, &a[0])?;
    Ok(Out::Done(Expr::list(v.iter().map(|(d, k)| Expr::rat(Rat::from(if r.is_neg() { -d } else { *d }) * Rat::from(10).pow(*k))).collect())))
}
/// The digits that are not 0, with their powers of ten.
fn values(cx: &mut Cx, x: &Expr) -> R<Vec<(i64, i64)>> {
    let Some(t) = plain(&rational(cx, x)?.abs()).filter(|t| t.len() < 400) else { return cx.refuse(No::Unsupported, "Only numbers whose digits end, and not too many of them, can be written as a sum of their digits") };
    let point = t.find('.').unwrap_or(t.len()) as i64;
    Ok(t.bytes().filter(|b| *b != b'.').enumerate().map(|(k, b)| ((b - b'0') as i64, point - 1 - k as i64)).filter(|x| x.0 > 0).collect())
}
const PLACES: [&str; 16] = ["millionths", "hundred thousandths", "ten thousandths", "thousandths", "hundredths", "tenths", "ones", "tens", "hundreds", "thousands", "ten thousands", "hundred thousands", "millions", "ten millions", "hundred millions", "billions"];
/// The value of a digit where it stands: the 7 in 4729 is worth 700.
pub fn place_value(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(d) = a[1].as_i64().filter(|d| (0..10).contains(d)) else { return cx.refuse(No::Input, "Ask for one digit, from 0 to 9") };
    let r = rational(cx, &a[0])?;
    let Some(t) = plain(&r.abs()).filter(|t| t.len() < 400) else { return cx.refuse(No::Unsupported, "Only numbers whose digits end can be taken apart here") };
    let point = t.find('.').unwrap_or(t.len()) as i64;
    let at: Vec<i64> = t.bytes().filter(|b| *b != b'.').enumerate().filter(|x| (x.1 - b'0') as i64 == d).map(|x| point - 1 - x.0 as i64).collect();
    if at.is_empty() {
        return cx.refuse(No::Input, say!("There is no {d} in {t}", d, t));
    }
    rows(at.into_iter().map(|k| (usize::try_from(k + 6).ok().and_then(|k| PLACES.get(k)).map_or(format!("10^{k}"), |p| p.to_string()), Expr::rat(Rat::from(d) * Rat::from(10).pow(k)))).collect())
}
/// The digit at a power of ten.
pub fn digit(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(k) = a[1].as_i64().filter(|k| k.abs() <= 100_000) else { return cx.refuse(No::Input, "The place is a power of ten: 0 for the ones, 1 for the tens, -1 for the tenths") };
    if k > 0 && a[0].as_rat().is_some_and(|r| r.abs() < Rat::from(10).pow(k)) {
        return cx.refuse(No::Undefined, "The number is too small to have a digit at this place");
    }
    let d = crate::round::settle(cx, &a[0], k, |r| (r.abs() * Rat::from(10).pow(-k)).floor() % Int::from(10))?;
    Ok(Out::Done(Expr::int(d)))
}
/// The digit with this number: behind the point if there is one, and otherwise from the left.
pub fn nth(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(n) = a[1].as_i64().filter(|n| *n <= 20_000) else { return cx.refuse(No::Unsupported, "Digits can be asked for up to the 20000th") };
    if let Some(i) = a[0].as_int() {
        let t = i.abs().to_string();
        return match t.as_bytes().get(n as usize - 1) {
            Some(b) => { cx.note("Counted from the left"); Ok(Out::Done(Expr::from((b - b'0') as i64))) }
            None => cx.refuse(No::Undefined, say!("This number has only {n} digits", n = t.len())),
        };
    }
    let at = |k: i64| move |r: &Rat| (r.abs() * Rat::from(10).pow(k)).floor() % Int::from(10);
    let d = crate::round::settle(cx, &a[0], -n, at(n))?;
    let whole = crate::round::settle(cx, &a[0], 0, |r| r.abs().floor())?;
    if whole.is_zero() {
        cx.note("Counted from the first digit after the point");
    } else {
        let k = whole.to_string().len() as i64;
        let other = if n <= k { Int::from((whole.to_string().as_bytes()[n as usize - 1] - b'0') as i64) } else { crate::round::settle(cx, &a[0], -n, at(n - k))? };
        cx.note(say!("Counted from the first digit after the point. If the digits before the point count as well, it is {other}", other = Expr::int(other)));
    }
    Ok(Out::Done(Expr::int(d)))
}
pub fn digit_sum(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].as_int().map_or(String::new(), |n| n.abs().to_string());
    cx.spend(t.len() as u64)?;
    if (2..=30).contains(&t.len()) {
        cx.note(say!("{sum}", sum = t.chars().map(String::from).collect::<Vec<_>>().join(" + ")));
    }
    Ok(Out::Done(Expr::from(t.bytes().map(|b| (b - b'0') as i64).sum::<i64>())))
}
pub fn digital_root(_: &mut Cx, a: &[Expr]) -> R {
    // The remainder by 9, with 9 for 0
    let n = a[0].as_int().cloned().unwrap_or(Int::from(0)).abs();
    Ok(Out::Done(if n.is_zero() { Expr::from(0) } else { Expr::int(&(&(&n - &Int::from(1)) % &Int::from(9)) + &Int::from(1)) }))
}
pub fn mixed(cx: &mut Cx, a: &[Expr]) -> R {
    let r = rational(cx, &a[0])?;
    let (w, rest) = r.abs().num().divrem(r.den());
    let sign = if r.is_neg() { "-" } else { "" };
    if rest.is_zero() || w.is_zero() {
        cx.note(if rest.is_zero() { "It is a whole number, so no fraction is left" } else { "It is less than one, so it has no whole part" });
        return text(r.to_string());
    }
    cx.note(say!("{n} divided by {d} is {w} with remainder {rest}", n = Expr::int(r.abs().num().clone()), d = Expr::int(r.den().clone()), w = Expr::int(w.clone()), rest = Expr::int(rest.clone())));
    text(format!("{sign}{w} {rest}/{}", r.den()))
}
/// What `$123.45` or `123 euros` is.
pub fn amount(t: &str) -> Option<Expr> {
    let t = t.trim().replace(',', "");
    let low = t.to_lowercase();
    let word = [("dollars", "USD"), ("dollar", "USD"), ("euros", "EUR"), ("euro", "EUR"), ("pounds", "GBP"), ("pound", "GBP")].iter().find_map(|(w, u)| Some(unit::quantity(unit::exact(low.strip_suffix(w)?.trim())?, u)));
    word.or_else(|| unit::read(&t)).filter(is_amount)
}
pub fn is_amount(e: &Expr) -> bool {
    e.args_of("Quantity").and_then(|q| q.get(1)).is_some_and(|u| u.as_str().is_some_and(|u| matches!(u, "$" | "USD" | "EUR" | "GBP" | "CAD" | "AUD")))
}
