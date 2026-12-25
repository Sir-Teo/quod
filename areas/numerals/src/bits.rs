//! Numbers in the memory of a computer.
use crate::read;
use crate::round::{fixed, places};
use crate::write::{rational, rows, text};
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::{Int, Rat};

fn power(k: u64) -> Int {
    Int::ONE.shl(k as usize)
}
/// `n` in exactly so many binary digits.
fn pattern(n: &Int, bits: u64) -> String {
    (0..bits as usize).rev().map(|k| if n.bit(k) { '1' } else { '0' }).collect()
}
pub fn complement(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(n), Some(bits)) = (a[0].as_int(), a[1].as_i64().filter(|b| (1..=4096).contains(b))) else { return cx.refuse(No::Input, "The number of bits goes from 1 to 4096") };
    let (half, all) = (power(bits as u64 - 1), power(bits as u64));
    if *n >= half || *n < -&half {
        return cx.refuse(No::Input, say!("With {bits} bits this goes only from {least} to {most}, and without a sign from 0 to {all}", bits, least = Expr::int(-&half), most = Expr::int(&half - &Int::ONE), all = Expr::int(&all - &Int::ONE)));
    }
    let of = |n: &Int| pattern(&if n.is_neg() { &all + n } else { n.clone() }, bits as u64);
    if n.is_neg() {
        cx.note(say!("The bits of {n} with every bit turned round, and 1 added", n = Expr::int(n.abs())));
    } else if !n.is_zero() {
        cx.note(say!("A number from 0 on is stored as it is. To take the two's complement of it, every bit is turned round and 1 is added; that stands for {m}: {t}", m = Expr::int(-n), t = of(&-n)));
    }
    text(of(n))
}
pub fn from_complement(cx: &mut Cx, a: &[Expr]) -> R {
    let t: String = a[0].as_str().unwrap_or("").chars().filter(|c| *c != ' ').collect();
    if t.is_empty() || t.len() > 4096 || t.contains(|c| c != '0' && c != '1') {
        return cx.refuse(No::Input, "This needs the bits themselves, such as 11111011");
    }
    let n = read::from_base(&t, 2).map_or(Int::from(0), |r| r.num().clone());
    cx.note(say!("Taken as all of the {bits} bits; the first one counts as -{first}", bits = t.len(), first = Expr::int(power(t.len() as u64 - 1))));
    Ok(Out::Done(Expr::int(if t.starts_with('1') { &n - &power(t.len() as u64) } else { n })))
}

/// The bits of the exponent and of the fraction, by IEEE 754.
fn format(cx: &Cx, bits: &Expr) -> R<(u64, u64)> {
    match bits.as_i64() { Some(16) => Ok((5, 10)), Some(32) => Ok((8, 23)), Some(64) => Ok((11, 52)), Some(128) => Ok((15, 112)), _ => cx.refuse(No::Input, "The formats of IEEE 754 that are known here have 16, 32, 64 or 128 bits") }
}
/// The bits of the nearest number of the format, a half to the even one, and its value unless it is infinite.
fn nearest(x: &Rat, (e, f): (u64, u64)) -> (Int, Option<Rat>) {
    let bias = (1i64 << (e - 1)) - 1;
    let two = |k: i64| if k < 0 { Rat::new(Int::ONE, power(-k as u64)) } else { Rat::from(power(k as u64)) };
    let r = x.abs();
    let sign = if x.is_neg() { power(e + f) } else { Int::from(0) };
    if r.is_zero() {
        return (sign, Some(r));
    }
    let mut k = r.num().bits() as i64 - r.den().bits() as i64;
    if two(k) > r {
        k -= 1;
    }
    let k = k.max(1 - bias);
    // In units of the last place
    let scaled = &r * &two(f as i64 - k);
    let floor = scaled.floor();
    let rest = &scaled - &Rat::from(floor.clone());
    let up = rest > Rat::frac(1, 2) || rest == Rat::frac(1, 2) && !floor.is_even();
    let n = if up { &floor + &Int::ONE } else { floor };
    // Below 2^f it is one of the smallest numbers; at 2^(f+1) the carry goes into the exponent by itself
    let code = &n + &(&Int::from(k + bias - 1) * &power(f));
    let top = &Int::from(2 * bias + 1) * &power(f);
    if code >= top { (&sign + &top, None) } else { (&sign + &code, Some(Rat::from(n) * two(k - f as i64)).map(|v| if x.is_neg() { -v } else { v })) }
}
fn hexadecimal(n: &Int, bits: u64) -> String {
    let t = pattern(n, bits);
    t.as_bytes().chunks(4).map(|c| char::from_digit(c.iter().fold(0, |s, b| 2 * s + (b - b'0') as u32), 16).unwrap_or('0').to_ascii_uppercase()).collect()
}
fn typed(cx: &mut Cx, x: &Expr) -> R<Rat> {
    let r = rational(cx, x)?;
    cx.spend((r.num().bits() + r.den().bits()) as u64 * 40 + 1000)?;
    if r.num().bits() + r.den().bits() > 40_000 { cx.refuse(No::Unsupported, "This number is too long for this") } else { Ok(r) }
}
pub fn float(cx: &mut Cx, a: &[Expr]) -> R {
    let ((e, f), r) = (format(cx, &a[1])?, typed(cx, &a[0])?);
    let bits = e + f + 1;
    let (code, v) = nearest(&r, (e, f));
    let t = pattern(&code, bits);
    let s = |t: &str| Expr::str(t);
    let Some(v) = v else {
        cx.note("The number is larger than all numbers of this format, so infinity is stored");
        return rows(vec![("sign".into(), s(&t[..1])), ("exponent".into(), s(&t[1..=e as usize])), ("fraction".into(), s(&t[1 + e as usize..])), ("hexadecimal".into(), Expr::str(hexadecimal(&code, bits)))]);
    };
    let full = places(&v).map(|k| fixed(&v, k)).filter(|t| t.len() <= 400);
    if v == r { cx.note("It is stored exactly") } else { cx.note("It cannot be stored exactly; this is the nearest number of the format") }
    let mut out = vec![("sign".into(), s(&t[..1])), ("exponent".into(), s(&t[1..=e as usize])), ("fraction".into(), s(&t[1 + e as usize..])), ("hexadecimal".into(), Expr::str(hexadecimal(&code, bits)))];
    if let Some(t) = full {
        out.push(("what is stored".into(), Expr::str(t)));
    }
    rows(out)
}
pub fn error(cx: &mut Cx, a: &[Expr]) -> R {
    let (form, r) = (format(cx, &a[1])?, typed(cx, &a[0])?);
    match nearest(&r, form).1 { Some(v) => Ok(Out::Done(Expr::rat(v - r))), None => cx.refuse(No::Undefined, "The number is larger than all numbers of this format") }
}
pub fn needed(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(n) = a[0].as_int().map(|n| n.abs()) else { return Ok(Out::Same) };
    let bits = (n.bits() as i64).max(1);
    if a[0].as_int().is_some_and(|n| n.is_neg()) {
        cx.note("This is without the sign, which takes one bit more");
    } else if n > Int::from(1) && (&n - &Int::from(1)).bits() as i64 != bits {
        cx.note(say!("To tell {n} different things apart, {k} bits are enough: they are numbered from 0", n = a[0].clone(), k = bits - 1));
    }
    Ok(Out::Done(Expr::from(bits)))
}
#[cfg(test)]
mod tests {
    use super::*;
    /// The processor's own conversions say what is right.
    #[test]
    fn as_the_processor_stores_it() {
        let mut g = 88172645463325252u64;
        for i in 0..20_000 {
            g ^= g << 13;
            g ^= g >> 7;
            g ^= g << 17;
            let r = Rat::new(Int::from(g as i64 >> (g % 50)), Int::from((g >> 20) as i64 % 100_000 + 1)) * Rat::from(2).pow(i % 2000 - 1100);
            // The library gives +0 for what is too small, and IEEE 754 keeps the sign
            let x = if r.is_neg() { -r.abs().to_f64() } else { r.to_f64() };
            assert_eq!(nearest(&r, (11, 52)).0, Int::from(x.to_bits()), "{r}");
            // From the 64 bits, so that nothing is rounded twice
            let x = Rat::from_f64(x).map_or(r, |r| r);
            assert_eq!(nearest(&x, (8, 23)).0, Int::from((x.to_f64() as f32).to_bits() as u64));
        }
    }
}
