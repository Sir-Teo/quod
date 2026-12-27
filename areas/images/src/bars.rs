//! Bar codes of lines: EAN and UPC, Code 128, Code 39 and Interleaved 2 of 5, drawn and read. Code 128 after ISO/IEC 15417,
//! Code 39 after ISO/IEC 16388.
use crate::{done, pic, qr::{self, Ink}, work::{light, otsu}};
use quod_area::{pixels::Pixels, say, Cx, No, Out, R};
use quod_expr::Expr;

/// The widths of the three dark and three light lines of each sign, 0 to 105; compared with python-barcode 0.16.1.
const CODE128: &str = "212222 222122 222221 121223 121322 131222 122213 122312 132212 221213 221312 231212 112232 122132 122231 113222 123122 123221 223211 221132 221231 213212 223112 312131 311222 321122 321221 312212 322112 322211 212123 212321 232121 111323 131123 131321 112313 132113 132311 211313 231113 231311 112133 112331 132131 113123 113321 133121 313121 211331 231131 213113 213311 213131 311123 311321 331121 312113 312311 332111 314111 221411 431111 111224 111422 121124 121421 141122 141221 112214 112412 122114 122411 142112 142211 241211 221114 413111 241112 134111 111242 121142 121241 114212 124112 124211 411212 421112 421211 212141 214121 412121 111143 111341 131141 114113 114311 411113 411311 113141 114131 311141 411131 211412 211214 211232";
const CODE39: &str = "nnnwwnwnn wnnwnnnnw nnwwnnnnw wnwwnnnnn nnnwwnnnw wnnwwnnnn nnwwwnnnn nnnwnnwnw wnnwnnwnn nnwwnnwnn wnnnnwnnw nnwnnwnnw wnwnnwnnn nnnnwwnnw wnnnwwnnn nnwnwwnnn nnnnnwwnw wnnnnwwnn nnwnnwwnn nnnnwwwnn wnnnnnnww nnwnnnnww wnwnnnnwn nnnnwnnww wnnnwnnwn nnwnwnnwn nnnnnnwww wnnnnnwwn nnwnnnwwn nnnnwnwwn wwnnnnnnw nwwnnnnnw wwwnnnnnn nwnnwnnnw wwnnwnnnn nwwnwnnnn nwnnnnwnw wwnnnnwnn nwwnnnwnn nwnwnwnnn nwnwnnnwn nwnnnwnwn nnnwnwnwn nwnnwnwnn";
/// The order of the signs of Code 39; behind them comes the star, which begins and ends a code.
const SIGNS39: &str = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ-. $/+%";
/// The digits of EAN with odd parity: widths of light, dark, light, dark. The right half has them with the colours changed, and
/// even parity is the right half read backwards.
const EAN: [[u8; 4]; 10] = [[3, 2, 1, 1], [2, 2, 2, 1], [2, 1, 2, 2], [1, 4, 1, 1], [1, 1, 3, 2], [1, 2, 3, 1], [1, 1, 1, 4], [1, 3, 1, 2], [1, 2, 1, 3], [3, 1, 1, 2]];
/// Which of the six digits on the left have even parity: that says the first digit.
const FIRST: [u8; 10] = [0, 0b001011, 0b001101, 0b001110, 0b010011, 0b011001, 0b011100, 0b010101, 0b010110, 0b011010];
/// Interleaved 2 of 5: 1 is a wide line.
const TWO: [&str; 10] = ["00110", "10001", "01001", "11000", "00101", "10100", "01100", "00011", "10010", "01010"];
pub const KINDS: [&str; 7] = ["QR", "EAN-13", "EAN-8", "UPC-A", "Code 128", "Code 39", "ITF"];

pub fn check_digit(d: &[u8]) -> u8 {
    // From the right every other digit counts three times
    let s: u32 = d.iter().rev().enumerate().map(|(k, x)| *x as u32 * if k % 2 == 0 { 3 } else { 1 }).sum();
    ((10 - s % 10) % 10) as u8
}
fn digits(t: &str) -> Option<Vec<u8>> {
    t.bytes().map(|b| b.is_ascii_digit().then(|| b - b'0')).collect()
}
/// The widths of the lines, dark first, or why there are none.
fn lines(t: &str, kind: &str) -> Result<Vec<u8>, quod_area::Say> {
    let d = digits(t);
    match kind {
        "EAN-13" | "EAN-8" | "UPC-A" => {
            let n = match kind { "EAN-13" => 13, "EAN-8" => 8, _ => 12 };
            let mut d = d.filter(|d| d.len() == n).ok_or_else(|| say!("{kind} has {n} digits, the last of which checks the others", kind, n))?;
            let c = check_digit(&d[..n - 1]);
            if d[n - 1] != c { return Err(say!("The last digit under this bar code checks the others and would have to be {c}. To draw {t} all the same, ask for Code 128", c = c as i64, t)) }
            if n == 12 { d.insert(0, 0) }
            let (left, right, even) = if n == 8 { (&d[..4], &d[4..], 0) } else { (&d[1..7], &d[7..], FIRST[d[0] as usize]) };
            let mut v = vec![1, 1, 1];
            for (k, x) in left.iter().enumerate() {
                let w = EAN[*x as usize];
                if even >> (left.len() - 1 - k) & 1 == 1 { v.extend(w.iter().rev()) } else { v.extend(w) }
            }
            v.extend([1; 5]);
            right.iter().for_each(|x| v.extend(EAN[*x as usize]));
            v.extend([1; 3]);
            Ok(v)
        }
        "Code 39" => {
            let all: Vec<&str> = CODE39.split(' ').collect();
            let mut v = vec![];
            for c in std::iter::once(None).chain(t.chars().map(Some)).chain([None]) {
                let k = match c { None => 43, Some(c) => SIGNS39.find(c).ok_or_else(|| say!("Code 39 has capital letters, digits and - . $ / + % and the space, but no {c}. Code 128 has it", c = c.to_string()))? };
                v.extend(all[k].bytes().map(|b| if b == b'w' { 3 } else { 1 }));
                v.push(1);
            }
            v.pop();
            Ok(v)
        }
        "ITF" => {
            let d = d.filter(|d| d.len() % 2 == 0 && !d.is_empty()).ok_or("Interleaved 2 of 5 holds an even number of digits and nothing else")?;
            let mut v = vec![1; 4];
            for p in d.chunks(2) { for (a, b) in TWO[p[0] as usize].bytes().zip(TWO[p[1] as usize].bytes()) { v.extend([a, b].map(|x| if x == b'1' { 3 } else { 1 })) } }
            v.extend([3, 1, 1]);
            Ok(v)
        }
        _ => {
            if t.is_empty() || !t.bytes().all(|b| (32..127).contains(&b)) { return Err("Code 128 holds plain letters, digits and signs without accents. A QR code holds every text".into()) }
            let b = t.as_bytes();
            let run = |k: usize| b[k..].iter().take_while(|c| c.is_ascii_digit()).count();
            // Pairs of digits take half the room, which is worth changing for from four digits at an end and six in the middle
            let pairs = |k: usize| { let n = run(k); n >= 6 || n >= 4 && (k == 0 || k + n == b.len()) || n == 2 && b.len() == 2 };
            let mut twos = pairs(0);
            let (mut v, mut k) = (vec![if twos { 105u32 } else { 104 }], 0);
            while k < b.len() {
                if twos {
                    if run(k) >= 2 { v.push((b[k] - b'0') as u32 * 10 + (b[k + 1] - b'0') as u32); k += 2 } else { v.push(100); twos = false }
                } else if pairs(k) && run(k) % 2 == 0 { v.push(99); twos = true } else { v.push(b[k] as u32 - 32); k += 1 }
            }
            v.push(v.iter().enumerate().map(|(k, x)| k.max(1) as u32 * x).sum::<u32>() % 103);
            let all: Vec<&str> = CODE128.split(' ').collect();
            Ok(v.iter().flat_map(|x| all[*x as usize].bytes().map(|b| b - b'0')).chain([2, 3, 3, 1, 1, 1, 2]).collect())
        }
    }
}
/// The kind that fits a text if none is asked for.
fn kind_for(t: &str) -> &'static str {
    let whole = |n| digits(t).is_some_and(|d| d.len() == n && check_digit(&d[..n - 1]) == d[n - 1]);
    if whole(13) { "EAN-13" } else if whole(12) { "UPC-A" } else if whole(8) { "EAN-8" } else { "Code 128" }
}
/// The ten digits of an old ISBN, if they are typed as one: after the word, with its dashes, or with an X at the end.
fn old_isbn(t: &str) -> Option<([u8; 9], bool)> {
    let r = t.strip_prefix("ISBN ");
    let s: String = r.unwrap_or(t).chars().filter(|c| !matches!(c, '-' | ' ')).collect();
    let d = digits(s.get(..9).filter(|_| s.len() == 10)?)?;
    let last = match s.as_bytes()[9] { b'X' | b'x' => 10, c @ b'0'..=b'9' => u32::from(c - b'0'), _ => return None };
    let right = (d.iter().zip((2..=10).rev()).map(|(d, k)| u32::from(*d) * k).sum::<u32>() + last) % 11 == 0;
    (r.is_some() || last == 10 && right || t.matches('-').count() == 3 && right).then_some((d.try_into().ok()?, right))
}
fn asked(cx: &mut Cx, a: &[Expr]) -> R<(String, &'static str)> {
    let t = a[0].as_str().unwrap_or("").trim();
    let k = a[1].as_str().unwrap_or("");
    if t.len() > 200 && k != "QR" { return cx.refuse(No::Unsupported, "This text is too long for a bar code of lines. A QR code holds more") }
    cx.spend(100_000)?;
    if let (true, Some((d, right))) = (matches!(k, "" | "EAN-13"), old_isbn(t)) {
        if !right { return cx.refuse(No::Input, "The last sign of this ISBN does not fit the others, so there is a slip in it") }
        let mut new = vec![9, 7, 8];
        new.extend(d);
        new.push(check_digit(&new));
        let new: String = new.iter().map(|x| (b'0' + x) as char).collect();
        cx.note(say!("Books carry the ISBN with 13 digits as their bar code: {new}, which is 978 in front of the old one with a new last digit", new = new.clone()));
        return Ok((new, "EAN-13"));
    }
    let kind = KINDS.iter().find(|x| **x == k).copied().unwrap_or_else(|| kind_for(t));
    let n = match kind { "EAN-13" => 13, "EAN-8" => 8, "UPC-A" => 12, "ITF" => 14, _ => 0 };
    let d = digits(t).unwrap_or_default();
    if d.len() + 1 == n {
        let c = check_digit(&d);
        cx.note(say!("The last digit, {c}, checks the others and was worked out", c = c as i64));
        return Ok((format!("{t}{c}"), kind));
    }
    // A wrong last digit is never silent, also where the lines can be drawn
    if let (true, [r @ .., last]) = (k.is_empty() && kind == "Code 128" && matches!(d.len(), 8 | 12 | 13) || kind == "ITF" && d.len() == 14, &d[..]) {
        if check_digit(r) != *last { cx.note(say!("This is not the number of an article: the last digit checks the others and would have to be {c}. So look for a slip of the pen first", c = check_digit(r) as i64)) }
    }
    Ok((t.into(), kind))
}
pub fn picture(cx: &mut Cx, a: &[Expr]) -> R {
    let (t, kind) = asked(cx, a)?;
    if kind == "QR" { return Ok(Out::Eval(Expr::call("QRCode", vec![a[0].clone()]))) }
    let v = lines(&t, kind).or_else(|m| cx.refuse(No::Input, m))?;
    cx.note(say!("This is a bar code of the kind {kind}. The white margins belong to it", kind));
    if !matches!(kind, "Code 128" | "Code 39") { cx.note("Numbers on goods are given out by GS1: one that you make up may belong to somebody else") }
    if kind == "Code 39" && t.as_bytes().windows(2).any(|w| b"$/+%".contains(&w[0]) && w[1].is_ascii_uppercase()) {
        cx.note("Readers that are set to the full ASCII form of Code 39 take one of the signs $ / + % together with the capital letter behind it as another sign. Code 128 has no such trap");
    }
    let at = |x: f64, y: f64| Expr::list(vec![Expr::real(x), Expr::real(y)]);
    let block = |x0: f64, y0: f64, x1: f64, y1: f64| Expr::call("Rectangle", vec![at(x0, y0), at(x1, y1)]);
    let wide = v.iter().map(|w| *w as f64).sum::<f64>();
    let high = (0.6 * wide).clamp(20.0, 70.0);
    let mut out = vec![Expr::sym("White"), block(-11.0, -12.0, wide + 11.0, high + 4.0), Expr::sym("Black")];
    let mut x = 0.0;
    for (k, w) in v.iter().enumerate() {
        if k % 2 == 0 { out.push(block(x, 0.0, x + *w as f64, high)) }
        x += *w as f64;
    }
    out.push(Expr::call("Text", vec![Expr::str(t), at(wide / 2.0, -6.0)]));
    let edge = |a: f64, b: f64| Expr::list(vec![Expr::real(a), Expr::real(b)]);
    Ok(Out::Done(Expr::call("Graphics", vec![Expr::list(out), Expr::call("Rule", vec![Expr::sym("PlotRange"), Expr::list(vec![edge(-11.0, wide + 11.0), edge(-12.0, high + 4.0)])])])))
}
/// The code as a picture made of points, which can be saved or read back.
pub fn points(cx: &mut Cx, a: &[Expr]) -> R {
    let (t, kind) = asked(cx, a)?;
    let size = a[2].as_i64().filter(|n| (1..=40).contains(n)).unwrap_or(0) as usize;
    if size == 0 { return cx.refuse(No::Input, "The thinnest line is from 1 to 40 points wide") }
    if kind == "QR" { return qr::points(cx, &[a[0].clone(), Expr::str("M")], size) }
    let v = lines(&t, kind).or_else(|m| cx.refuse(No::Input, m))?;
    let mut row = vec![255u8; 11 * size];
    for (k, w) in v.iter().enumerate() { row.resize(row.len() + *w as usize * size, if k % 2 == 0 { 0 } else { 255 }) }
    row.resize(row.len() + 11 * size, 255);
    let (w, high, edge) = (row.len(), 50 * size, 5 * size);
    let mut out = vec![255u8; w * edge];
    (0..high).for_each(|_| out.extend(&row));
    out.resize(out.len() + w * edge, 255);
    done(Pixels::new(w, high + 2 * edge, 1, out))
}

// ---------- reading ----------
/// How far these lines are from widths that a sign has, both as shares of the whole.
fn off(r: &[f64], want: &[u8]) -> f64 {
    let (a, b) = (r.iter().sum::<f64>(), want.iter().map(|w| *w as f64).sum::<f64>());
    r.iter().zip(want).map(|(x, w)| (x / a * b - *w as f64).abs()).fold(0.0, f64::max)
}
fn ean_digit(r: &[f64]) -> Option<(u8, bool)> {
    let tries = (0..10u8).flat_map(|d| { let mut w = EAN[d as usize]; let odd = off(r, &w); w.reverse(); [(odd, d, false), (off(r, &w), d, true)] });
    tries.min_by(|a, b| a.0.total_cmp(&b.0)).filter(|b| b.0 < 0.75).map(|b| (b.1, b.2))
}
/// `r` begins with a dark line; `before` is the light in front of it.
fn ean(r: &[f64], before: f64) -> Option<(String, &'static str)> {
    let d = ean_digits(r, before).filter(|d| check_digit(&d[..d.len() - 1]) == d[d.len() - 1])?;
    let t: String = d.iter().map(|x| (b'0' + x) as char).collect();
    Some(if d.len() == 8 { (t, "EAN-8") } else if d[0] == 0 { (t[1..].into(), "UPC-A") } else { (t, "EAN-13") })
}
fn ean_digits(r: &[f64], before: f64) -> Option<Vec<u8>> {
    for (n, half) in [(59, 6), (43, 4)] {
        let Some(r) = r.get(..=n).or(r.get(..n)) else { continue };
        let one = r[..n].iter().sum::<f64>() / (14.0 * half as f64 + 11.0);
        let guard = [0, 1, 2, 3 + 4 * half, 4 + 4 * half, 5 + 4 * half, 6 + 4 * half, 7 + 4 * half, n - 3, n - 2, n - 1];
        if guard.iter().any(|k| (r[*k] - one).abs() > 0.8 * one) || before < 5.0 * one || r.get(n).is_some_and(|e| *e < 5.0 * one) { continue }
        let part = |from: usize| -> Option<Vec<(u8, bool)>> { r[from..from + 4 * half].chunks(4).map(ean_digit).collect() };
        let (Some(a), Some(b)) = (part(3), part(8 + 4 * half)) else { continue };
        if b.iter().any(|x| x.1) { continue }
        let even = a.iter().fold(0u8, |v, x| v << 1 | x.1 as u8);
        let mut d: Vec<u8> = a.iter().chain(&b).map(|x| x.0).collect();
        if half == 6 { match FIRST.iter().position(|f| *f == even) { Some(f) => d.insert(0, f as u8), None => continue } } else if even != 0 { continue }
        return Some(d);
    }
    None
}
fn code128(r: &[f64], before: f64, all: &[Vec<u8>]) -> Option<(String, &'static str)> {
    let sign = |r: &[f64]| (0..106).map(|k| (off(r, &all[k]), k)).min_by(|a, b| a.0.total_cmp(&b.0)).filter(|b| b.0 < 0.75).map(|b| b.1);
    let first = sign(r.get(..6)?).filter(|k| *k > 102)?;
    if before < 5.0 * r[..6].iter().sum::<f64>() / 11.0 { return None }
    let (mut v, mut at) = (vec![first], 6);
    loop {
        if r.get(at..at + 7).is_some_and(|s| off(s, &[2, 3, 3, 1, 1, 1, 2]) < 0.75) { break }
        v.push(sign(r.get(at..at + 6)?)?);
        at += 6;
    }
    let check = v.pop()?;
    if v.len() < 2 || v.iter().enumerate().map(|(k, x)| k.max(1) * x).sum::<usize>() % 103 != check { return None }
    let (mut set, mut out, mut once) = (first - 103, String::new(), None);
    for x in &v[1..] {
        let now = once.take().unwrap_or(set);
        match (now, *x) {
            (2, x @ 0..=99) => out += &format!("{x:02}"),
            (_, 102) => {} // the sign that begins numbers of GS1
            (1, x @ 0..=95) => out.push((x as u8 + 32) as char),
            (0, x @ 0..=63) => out.push((x as u8 + 32) as char),
            (0, x @ 64..=95) => out.push((x as u8 - 64) as char),
            (0 | 1, 98) => once = Some(1 - now),
            (0, 100) | (2, 100) => set = 1,
            (1, 101) | (2, 101) => set = 0,
            (0 | 1, 99) => set = 2,
            _ => return None,
        }
    }
    Some((out, "Code 128"))
}
/// Two of five lines, or three of nine, are wide.
fn wide_ones(r: &[f64], many: usize) -> Option<String> {
    let mut s = r.to_vec();
    s.sort_by(f64::total_cmp);
    let (thin, thick) = (s[r.len() - many - 1], s[r.len() - many]);
    if thick < 1.5 * thin || s[r.len() - 1] > 2.2 * thick || thin > 2.5 * s[0] { return None }
    let cut = (thin + thick) / 2.0;
    Some(r.iter().map(|x| if *x > cut { 'w' } else { 'n' }).collect())
}
fn code39(r: &[f64], before: f64, all: &[&str]) -> Option<(String, &'static str)> {
    let sign = |r: &[f64]| { let w = wide_ones(r, 3)?; all.iter().position(|a| *a == w) };
    if sign(r.get(..9)?)? != 43 || before < r[..9].iter().sum::<f64>() / 3.0 { return None }
    let (mut out, mut at) = (String::new(), 10);
    loop {
        let k = sign(r.get(at..at + 9)?)?;
        if k == 43 { break }
        out.push(SIGNS39.as_bytes()[k] as char);
        at += 10;
    }
    (out.len() > 1).then_some((out, "Code 39"))
}
fn itf(r: &[f64], before: f64) -> Option<(String, &'static str)> {
    let one = r.get(..4)?.iter().sum::<f64>() / 4.0;
    if r[..4].iter().any(|x| (x - one).abs() > 0.6 * one) || before < 8.0 * one { return None }
    let (mut d, mut at) = (vec![], 4);
    while let Some(p) = r.get(at..at + 10) {
        let half = |k: usize| { let v: Vec<f64> = p.iter().skip(k).step_by(2).copied().collect(); let w = wide_ones(&v, 2)?; TWO.iter().position(|t| t.bytes().zip(w.bytes()).all(|(a, b)| (a == b'1') == (b == b'w'))) };
        let (Some(a), Some(b)) = (half(0), half(1)) else { break };
        d.extend([a as u8, b as u8]);
        at += 10;
    }
    let end = r.get(at..at + 3)?;
    let quiet = r.get(at + 3).is_none_or(|e| *e >= 8.0 * one);
    // Nothing in this code says that it was read rightly, so a short one may be part of something else
    if d.len() < 6 || !quiet || end[0] < 1.6 * end[1].max(end[2]) { return None }
    if d.len() == 14 && check_digit(&d[..13]) != d[13] { return None }
    Some((d.iter().map(|x| (b'0' + x) as char).collect(), "ITF"))
}
fn read(p: &Ink) -> Option<(String, &'static str)> {
    let all128: Vec<Vec<u8>> = CODE128.split(' ').map(|t| t.bytes().map(|b| b - b'0').collect()).collect();
    let all39: Vec<&str> = CODE39.split(' ').collect();
    let mut seen: Vec<((String, &'static str), usize)> = vec![];
    for across in [true, false] {
        let (long, many) = if across { (p.wide, p.high) } else { (p.high, p.wide) };
        let tries = many.min(60);
        for k in 0..tries {
            let l = (2 * k + 1) * many / (2 * tries);
            let line: Vec<bool> = (0..long).map(|x| if across { p.dark[l * p.wide + x] } else { p.dark[x * p.wide + l] }).collect();
            let mut runs: Vec<f64> = line.chunk_by(|a, b| a == b).map(|r| r.len() as f64).collect();
            let mut dark = line.first() == Some(&true);
            // The edge of the picture is as good as white
            if dark { runs.insert(0, 1e9); dark = false }
            if runs.len() % 2 == 0 { runs.push(1e9) }
            debug_assert!(!dark);
            for _ in 0..2 {
                for k in (1..runs.len()).step_by(2) {
                    let (r, before) = (&runs[k..], if k == 1 { 1e9 } else { runs[k - 1] });
                    let Some(f) = ean(r, before).or_else(|| code128(r, before, &all128)).or_else(|| code39(r, before, &all39)).or_else(|| itf(r, before)) else { continue };
                    let f = match seen.iter_mut().find(|s| s.0 == f) { Some(s) => { s.1 += 1; s } None => { seen.push((f, 1)); continue } };
                    // On two lines the same, or on three where nothing else checks it
                    if f.1 >= if matches!(f.0.1, "Code 39" | "ITF") { 3 } else { 2 } { return Some(f.0.clone()) }
                }
                runs.reverse();
            }
        }
    }
    None
}
/// A bar code for goods whose lines are clear and whose last digit is wrong: the digits, and what the last would have to be.
fn slipped(p: &Ink) -> Option<(String, u8)> {
    let mut seen: Vec<(Vec<u8>, usize)> = vec![];
    for k in 0..p.high.min(60) {
        let l = (2 * k + 1) * p.high / (2 * p.high.min(60));
        let mut runs: Vec<f64> = p.dark[l * p.wide..(l + 1) * p.wide].chunk_by(|a, b| a == b).map(|r| r.len() as f64).collect();
        if p.dark[l * p.wide] { runs.insert(0, 1e9) }
        if runs.len() % 2 == 0 { runs.push(1e9) }
        for _ in 0..2 {
            for k in (1..runs.len()).step_by(2) {
                let Some(d) = ean_digits(&runs[k..], if k == 1 { 1e9 } else { runs[k - 1] }) else { continue };
                match seen.iter_mut().find(|s| s.0 == d) { Some(s) => s.1 += 1, None => seen.push((d, 1)) }
            }
            runs.reverse();
        }
    }
    let (d, _) = seen.into_iter().max_by_key(|s| s.1).filter(|s| s.1 >= 5)?;
    let c = check_digit(&d[..d.len() - 1]);
    (c != d[d.len() - 1]).then(|| (d.iter().map(|x| (b'0' + x) as char).collect(), c))
}
/// Dark where a point is darker than the mean around it: for a photograph with a shadow on it.
fn local(l: &[u8], w: usize, h: usize) -> Vec<bool> {
    let r = (w.min(h) / 12).max(8);
    let mut sum = vec![0u64; (w + 1) * (h + 1)];
    for y in 0..h {
        let mut row = 0;
        for x in 0..w { row += l[y * w + x] as u64; sum[(y + 1) * (w + 1) + x + 1] = sum[y * (w + 1) + x + 1] + row }
    }
    (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).map(|(x, y)| {
        let (a, b, c, d) = (x.saturating_sub(r), (x + r + 1).min(w), y.saturating_sub(r), (y + r + 1).min(h));
        let s = sum[d * (w + 1) + b] + sum[c * (w + 1) + a] - sum[c * (w + 1) + b] - sum[d * (w + 1) + a];
        (l[y * w + x] as u64 + 6) * ((b - a) * (d - c)) as u64 <= s
    }).collect()
}
pub fn recognize(cx: &mut Cx, a: &[Expr]) -> R {
    let p = pic(cx, &a[0])?;
    // A code never needs millions of points
    let n = (1..).find(|n| (p.wide / n) * (p.high / n) <= 3_000_000).unwrap_or(1);
    let p = if n > 1 { p.smaller(n) } else { p };
    cx.spend(150 * (p.wide * p.high) as u64 / 8 + 30_000_000)?;
    let _room = cx.room(12 * (p.wide * p.high) as u64)?;
    // What lets everything through stands on white
    let p = if p.channels == 4 { Pixels::new(p.wide, p.high, 3, p.data.chunks_exact(4).flat_map(|c| [0, 1, 2].map(|j| ((c[j] as u32 * c[3] as u32 + 255 * (255 - c[3] as u32)) / 255) as u8)).collect()) } else { p };
    let (w, h, l) = (p.wide, p.high, light(&p));
    let t = otsu(&l);
    let first: Vec<bool> = l.iter().map(|x| *x <= t).collect();
    let light_on_dark: Vec<bool> = first.iter().map(|d| !d).collect();
    let mut unknown = None;
    for dark in [first, local(&l, w, h), light_on_dark] {
        let ink = Ink { wide: w, high: h, dark: &dark };
        match qr::read(&ink) {
            Some(qr::Read::Text(t, wrong, level)) => {
                cx.note(if wrong > 0 { say!("A QR code of the level {level}. {wrong} of its bytes were damaged and could be repaired", level, wrong) } else { say!("A QR code of the level {level}, without a fault", level) });
                if t.contains("://") { cx.note("It holds an address. Look where it leads before you open it; nothing was opened here") }
                return Ok(Out::Done(Expr::str(t)));
            }
            Some(qr::Read::Unknown(m)) => unknown = Some(quod_area::Say::from(m)),
            None => {}
        }
        if let Some((t, kind)) = read(&ink) {
            cx.note(say!("A bar code of the kind {kind}", kind));
            return Ok(Out::Done(Expr::str(t)));
        }
        if unknown.is_none() { unknown = slipped(&ink).map(|(t, c)| say!("The lines say {t}, but the last digit checks the others and would have to be {c}. So either a digit was read wrong or the code itself is wrong", t, c = c as i64)) }
    }
    cx.refuse(No::Undefined, unknown.unwrap_or_else(|| "No QR code and no bar code was found that can be read here. It helps if the code fills most of the picture, lies straight and is sharp".into()))
}
