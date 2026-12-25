//! Numbers with a digit that finds typing errors: books, goods, cards, bank accounts, journals, telephones, cars.
use quod_area::{Cx, No, Out, R, say};
use quod_expr::Expr;

/// The signs without spaces and hyphens, in capitals.
fn bare(t: &str) -> String {
    t.chars().filter(|c| !matches!(c, ' ' | '-' | '\u{2010}'..='\u{2013}' | '.')).collect::<String>().to_uppercase()
}
/// A number as it stands on a thing: digits, perhaps in groups, or letters and digits. Kept as it was typed.
pub fn code(t: &str) -> Option<Expr> {
    let b = bare(t);
    (b.len() >= 4 && b.len() <= 40 && b.chars().all(|c| c.is_ascii_alphanumeric()) && b.chars().filter(char::is_ascii_digit).count() >= 4).then(|| Expr::str(t.trim()))
}
pub fn is_code(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| code(t).is_some())
}
/// The sum over the digits from the right, where the last digit counts `first` times and the one before `second` times.
fn digits(t: &str) -> Option<Vec<u32>> {
    t.chars().map(|c| c.to_digit(10)).collect()
}
/// The digit that ends an article number: the digit before it counts three times, the next one once, and so on.
/// The eleven digits that the first seven of a UPC-E stand for: the last of them says where zeros were left out.
fn long_upc(d: &[u32]) -> Option<Vec<u32>> {
    let [s @ (0 | 1), a, b, c, e, f, k] = *d else { return None };
    let z = 0;
    Some(match k { 0..=2 => vec![s, a, b, k, z, z, z, z, c, e, f], 3 => vec![s, a, b, c, z, z, z, z, z, e, f], 4 => vec![s, a, b, c, e, z, z, z, z, z, f], _ => vec![s, a, b, c, e, f, z, z, z, z, k] })
}
fn goods(d: &[u32]) -> u32 {
    let s: u32 = d.iter().rev().enumerate().map(|(i, x)| if i % 2 == 0 { 3 * x } else { *x }).sum();
    (10 - s % 10) % 10
}
/// Luhn: every second digit twice, beginning with the last one before the check digit.
fn luhn(d: &[u32]) -> u32 {
    let s: u32 = d.iter().rev().enumerate().map(|(i, x)| if i % 2 == 0 { x * 2 / 10 + x * 2 % 10 } else { *x }).sum();
    (10 - s % 10) % 10
}
/// Weights 2, 3, 4 from the right and the rest by 11: books before 2007 and journals.
fn eleven(d: &[u32]) -> char {
    let s: usize = d.iter().rev().enumerate().map(|(i, x)| (i + 2) * *x as usize).sum();
    match (11 - s % 11) % 11 { 10 => 'X', n => char::from(b'0' + n as u8) }
}
/// Says whether the last sign is the one that the others ask for.
fn judge(cx: &mut Cx, last: char, right: char, what: &str) -> R {
    if last != right {
        cx.note(say!("The last sign would have to be {right} and not {last}. A digit is wrong or two are exchanged, and it need not be the last one", right = right.to_string(), last = last.to_string()));
    } else {
        cx.note(say!("The check digit fits. Whether there is such {what}, a sum cannot tell", what));
    }
    Ok(Out::Done(Expr::sym(if last == right { "True" } else { "False" })))
}
fn wrong<T>(cx: &Cx, s: &'static str) -> R<T> {
    cx.refuse(No::Input, s)
}
/// Splits off the last sign, with only digits before it.
fn cut(cx: &Cx, e: &Expr, lens: &[usize], says: &'static str) -> R<(Vec<u32>, char)> {
    let mut t = bare(e.as_str().unwrap_or(""));
    let n = t.len();
    match (lens.contains(&n).then(|| t.pop()).flatten(), digits(&t)) { (Some(c), Some(d)) if c.is_ascii_digit() || c == 'X' => Ok((d, c)), _ => wrong(cx, says) }
}
pub fn book(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, c) = cut(cx, &a[0], &[10, 13], "The number of a book has 10 or 13 digits, and only the last of 10 may be an X")?;
    if d.len() == 9 {
        return judge(cx, c, eleven(&d), "a book");
    }
    if d[..3] != [9, 7, 8] && d[..3] != [9, 7, 9] {
        cx.note("Thirteen digits for a book begin with 978 or 979");
        return Ok(Out::Done(Expr::sym("False")));
    }
    judge(cx, c, char::from(b'0' + goods(&d) as u8), "a book")
}
pub fn book_digit(cx: &mut Cx, a: &[Expr]) -> R {
    match digits(&bare(a[0].as_str().unwrap_or(""))) {
        Some(d) if d.len() == 9 => Ok(Out::Done(Expr::str(&eleven(&d).to_string()))),
        Some(d) if d.len() == 12 && d[0] == 9 && d[1] == 7 && d[2] >= 8 => Ok(Out::Done(Expr::str(&goods(&d).to_string()))),
        _ => wrong(cx, "This takes the first 9 digits of the number of a book, or the first 12, which begin with 978 or 979"),
    }
}
pub fn book_other(cx: &mut Cx, a: &[Expr]) -> R {
    let (mut d, c) = cut(cx, &a[0], &[10, 13], "The number of a book has 10 or 13 digits")?;
    let text = |d: &[u32]| d.iter().map(u32::to_string).collect::<String>();
    if d.len() == 9 {
        if eleven(&d) != c { return wrong(cx, "The check digit of this number does not fit, so it is not turned into another one") }
        d.splice(0..0, [9, 7, 8]);
        return Ok(Out::Done(Expr::str(&format!("{}{}", text(&d), goods(&d)))));
    }
    if c.to_digit(10) != Some(goods(&d)) { return wrong(cx, "The check digit of this number does not fit, so it is not turned into another one") }
    if d[..3] != [9, 7, 8] { return wrong(cx, "Only numbers that begin with 978 have a form with 10 digits") }
    Ok(Out::Done(Expr::str(&format!("{}{}", text(&d[3..]), eleven(&d[3..])))))
}
pub fn article(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, c) = cut(cx, &a[0], &[8, 12, 13, 14], "The number under a bar code has 8, 12, 13 or 14 digits")?;
    // Eight digits that begin with 0 or 1 can be the short form of a UPC, whose check digit is that of the long one
    if let (Some(long), Some(last)) = (long_upc(&d), c.to_digit(10)) {
        if goods(&d) != last && goods(&long) == last {
            cx.note(say!("This is the short form UPC-E of {long}, whose check digit fits", long = long.iter().chain([&last]).map(u32::to_string).collect::<String>()));
            return Ok(Out::Done(Expr::sym("True")));
        }
    }
    judge(cx, c, char::from(b'0' + goods(&d) as u8), "an article")
}
pub fn article_digit(cx: &mut Cx, a: &[Expr]) -> R {
    match digits(&bare(a[0].as_str().unwrap_or(""))) {
        Some(d) if matches!(d.len(), 7 | 11 | 12 | 13) => Ok(Out::Done(Expr::from(goods(&d) as i64))),
        _ => wrong(cx, "This takes the digits without the last one: 7, 11, 12 or 13"),
    }
}
pub fn card(cx: &mut Cx, a: &[Expr]) -> R {
    let lens: Vec<usize> = (12..=19).collect();
    let (d, c) = cut(cx, &a[0], &lens, "The number of a card has 12 to 19 digits")?;
    cx.note("The number was only added up here, and it went nowhere. Still, never type the number of your own card where you need not");
    judge(cx, c, char::from(b'0' + luhn(&d) as u8), "a card")
}
pub fn luhn_digit(cx: &mut Cx, a: &[Expr]) -> R {
    match digits(&bare(a[0].as_str().unwrap_or(""))) { Some(d) => Ok(Out::Done(Expr::from(luhn(&d) as i64))), None => wrong(cx, "This takes digits only") }
}
pub fn luhn_fits(cx: &mut Cx, a: &[Expr]) -> R {
    let d = digits(&bare(a[0].as_str().unwrap_or(""))).filter(|d| d.len() > 1);
    match d.as_deref().and_then(<[_]>::split_last) { Some((c, d)) => Ok(Out::Done(Expr::bool(luhn(d) == *c))), None => wrong(cx, "This takes a number of at least two digits") }
}
pub fn phone(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, c) = cut(cx, &a[0], &[15], "The number of a mobile telephone has 15 digits")?;
    judge(cx, c, char::from(b'0' + luhn(&d) as u8), "a telephone")
}
pub fn journal(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, c) = cut(cx, &a[0], &[8], "The number of a journal has 8 digits, and the last may be an X")?;
    judge(cx, c, eleven(&d), "a journal")
}
/// The rest of an account number by 97: the first four signs go to the end, and letters count from 10.
fn account_rest(t: &str) -> Option<u32> {
    let (head, body) = t.split_at_checked(4)?;
    format!("{body}{head}").chars().try_fold(0u32, |r, c| { let v = c.to_digit(36)?; Some(if v > 9 { (r * 100 + v) % 97 } else { (r * 10 + v) % 97 }) })
}
pub fn account(cx: &mut Cx, a: &[Expr]) -> R {
    let t = bare(a[0].as_str().unwrap_or(""));
    let b = t.as_bytes();
    if !(15..=34).contains(&t.len()) || !b[..2].iter().all(u8::is_ascii_uppercase) || !b[2..4].iter().all(u8::is_ascii_digit) {
        return wrong(cx, "An IBAN begins with two letters for the country and two digits, and has 15 to 34 signs");
    }
    // 00, 01 and 99 leave the right rest as well and are never given
    let ok = account_rest(&t) == Some(1) && (2..=98).contains(&t[2..4].parse::<u32>().unwrap_or(0));
    if ok {
        cx.note("The two check digits fit. Each country has its own length, which is not looked at here, and whether there is such an account only the bank knows");
    } else {
        cx.note("The check digits do not fit: a sign is wrong, missing or exchanged");
    }
    Ok(Out::Done(Expr::sym(if ok { "True" } else { "False" })))
}
pub fn car(cx: &mut Cx, a: &[Expr]) -> R {
    let t = bare(a[0].as_str().unwrap_or(""));
    const WEIGHTS: [u32; 17] = [8, 7, 6, 5, 4, 3, 2, 10, 0, 9, 8, 7, 6, 5, 4, 3, 2];
    let value = |c: char| match c { '0'..='9' => c.to_digit(10), 'A'..='H' => Some(c as u32 - 64), 'J'..='N' => Some(c as u32 - 73), 'P' => Some(7), 'R' => Some(9), 'S'..='Z' => Some(c as u32 - 81), _ => None };
    let v: Option<Vec<u32>> = t.chars().map(value).collect();
    let Some(v) = v.filter(|v| v.len() == 17) else { return wrong(cx, "The number of a car has 17 signs, without I, O and Q") };
    let r = v.iter().zip(WEIGHTS).map(|(a, b)| a * b).sum::<u32>() % 11;
    let right = if r == 10 { 'X' } else { char::from(b'0' + r as u8) };
    let have = t.as_bytes()[8] as char;
    cx.note(if have == right { say!("The check digit in the ninth place fits") } else { say!("The ninth sign would have to be {right} and not {have}. Only cars for North America must have this check digit; others may have anything there", right = right.to_string(), have = have.to_string()) });
    Ok(Out::Done(Expr::sym(if have == right { "True" } else { "False" })))
}
