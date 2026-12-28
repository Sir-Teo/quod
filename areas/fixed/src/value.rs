//! Numbers put into a format, taken out of it, added and multiplied, with every bit shown.
use crate::format::{self, decimal, figure, findings, format as kept, grid, number, round, row, rule, s, way, Format, WAYS};
use quod_area::{draw::Picture, fold, say, unit, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::{Int, Rat};

fn steps(x: &Rat, f: &Format) -> Rat {
    x / &f.step()
}
/// A half that rounding has to decide: worth a word, because programs do not agree.
fn tie(x: &Rat) -> bool {
    !x.is_int() && (x * &Rat::from(2)).is_int()
}
pub fn put(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, f, by) = (number(cx, &a[0])?, kept(cx, &a[1])?, way(cx, &a[2])?);
    let raw = steps(&x, &f);
    let Some(n) = round(&raw, by) else { return cx.refuse(No::Input, "This way of rounding is not known") };
    if tie(&raw) { cx.note(say!("The number lies exactly between two values of the format. Rounded {w}", w = WAYS.iter().find(|w| w.0 == by).map_or("", |w| w.1))) }
    let typed = decimal(&x);
    if !f.holds(&n) {
        let [lo, hi] = f.range();
        let (kept, wrapped) = (f.clamp(&n), f.wrap(&n));
        cx.note("Saturated means that the value stops at the end of the range, as signal processors can do. Wrapped means that the bits which do not fit are lost, as in the ordinary arithmetic of processors");
        let near = if x > hi { say!("{n} ends at {e}", n = f.name(), e = decimal(&hi)) } else { say!("{n} begins at {e}", n = f.name(), e = decimal(&lo)) };
        let show = |n: &Int| format!("{}, stored as {} (hex {})", decimal(&f.value(n)), n, f.hex(n));
        return findings("ToFixed", a, format!("{typed} does not fit: {}. Saturated it becomes {}, wrapped around {}", near.text(&|e| e.to_string()), decimal(&f.value(&kept)), decimal(&f.value(&wrapped))), vec![rule("Fits", Expr::bool(false)), row("Saturated", show(&kept)), row("Wrapped around", show(&wrapped)), row("Format", f.both())]);
    }
    let v = f.value(&n);
    let off = &v - &x;
    let says = if off.is_zero() { format!("{typed} is stored in {} without an error, as {n} (hex {})", f.name(), f.hex(&n)) } else { format!("{typed} becomes {} in {}, stored as {n} (hex {}). That is {} too {}", decimal(&v), f.name(), f.hex(&n), decimal(&off.abs()), if off.is_neg() { "small" } else { "large" }) };
    let mut v = vec![row("Stored number", n.to_string()), row("Bits", f.pattern(&n, true)), row("Hexadecimal", f.hex(&n)), row("Value", decimal(&v)), row("Error", decimal(&off))];
    if !off.is_zero() {
        v.push(row("Error in steps", decimal(&steps(&off, &f))));
        if !x.is_zero() { v.push(row("Error in %", figure(&(&(&off / &x).abs() * &Rat::from(100))))) }
    }
    v.push(row("Format", f.both()));
    findings("ToFixed", a, says, v)
}
/// The number of steps, and whether it fits, for the functions that other calculations use.
fn placed(cx: &mut Cx, a: &[Expr]) -> R<(Int, Format)> {
    let (x, f, by) = (number(cx, &a[0])?, kept(cx, &a[1])?, way(cx, &a[2])?);
    let n = round(&steps(&x, &f), by).unwrap_or_else(|| Int::from(0i64));
    match a[3].as_str() {
        Some("saturate") => Ok((f.clamp(&n), f)),
        Some("wrap") => Ok((f.wrap(&n), f)),
        Some("refuse") if !f.holds(&n) => cx.refuse(No::Undefined, say!("{x} does not fit into {f}. Overflow -> \"saturate\" or \"wrap\" says what is to happen then", x = decimal(&x), f = f.name())),
        Some("refuse") => Ok((n, f)),
        _ => cx.refuse(No::Input, "Overflow is \"refuse\", \"saturate\" or \"wrap\""),
    }
}
pub fn value(cx: &mut Cx, a: &[Expr]) -> R {
    placed(cx, a).map(|(n, f)| Out::Done(Expr::rat(f.value(&n))))
}
pub fn stored(cx: &mut Cx, a: &[Expr]) -> R {
    placed(cx, a).map(|(n, _)| Out::Done(Expr::rat(Rat::from(n))))
}
pub fn error(cx: &mut Cx, a: &[Expr]) -> R {
    let x = number(cx, &a[0])?;
    let (n, f) = placed(cx, &[a[0].clone(), a[1].clone(), a[2].clone(), s("refuse")])?;
    cx.note("What is stored less what was meant, so an error above 0 is too much");
    Ok(Out::Done(Expr::rat(&f.value(&n) - &x)))
}

// ---------- back again ----------
/// `0x0CCD`, `0CCDh`, `0b0101`, `1011 0100`, `0.110`, `3277`: kept as text, because 1011 is a word of bits and also a number.
pub fn read_word(t: &str) -> Option<Expr> {
    let low = fold(t.trim());
    let low = ["the ", "bits ", "raw ", "hex ", "word "].iter().fold(low.as_str(), |t, w| t.strip_prefix(w).unwrap_or(t));
    is_word(&s(low)).then(|| s(low))
}
/// "0x0CCD in Q15": bits in hexadecimal are never meant as a number to be stored.
pub fn hex_in(t: &str) -> Option<Expr> {
    let low = fold(t.trim());
    let (w, f) = [" as ", " in ", " to "].iter().find_map(|w| low.split_once(w))?;
    let w = read_word(w).filter(|w| w.as_str().is_some_and(|t| t.starts_with("0x")))?;
    Some(Expr::call("FromFixed", vec![w, format::read(f)?]))
}
pub fn is_word(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| word(t).is_some())
}
enum Word { Bits(String), Hex(Int, usize), Whole(Int) }
fn word(t: &str) -> Option<Word> {
    let t: String = t.trim().chars().filter(|c| *c != ' ' && *c != '_').collect();
    let hex = t.strip_prefix("0x").or_else(|| t.strip_suffix('h').filter(|t| t.starts_with(|c: char| c.is_ascii_digit()))).or_else(|| t.strip_suffix("hex")).or_else(|| Some(t.as_str()).filter(|t| t.len() % 2 == 0 && t.contains(|c: char| c.is_ascii_digit()) && t.contains(|c: char| c.is_ascii_alphabetic())));
    if let Some(h) = hex {
        if h.is_empty() || h.len() > 16 || !h.chars().all(|c| c.is_ascii_hexdigit()) { return None }
        return Some(Word::Hex(Int::from(u64::from_str_radix(h, 16).ok()?), h.len()));
    }
    let bits = t.strip_prefix("0b").unwrap_or(&t);
    let plain = bits.replacen('.', "", 1);
    if plain.len() > 3 && plain.len() < 65 && plain.bytes().all(|b| matches!(b, b'0' | b'1')) { return Some(Word::Bits(bits.into())) }
    if t.len() < 22 { Int::parse(&t).map(Word::Whole) } else { None }
}
pub fn back(cx: &mut Cx, a: &[Expr]) -> R {
    let f = kept(cx, &a[1])?;
    let size = f.bits as usize;
    let n = match a[0].as_str().and_then(word) {
        Some(Word::Bits(b)) => {
            let at = b.find('.').map(|k| b.len() - k - 1);
            if at.is_some_and(|n| n as i64 != f.frac) { return cx.refuse(No::Input, say!("The point stands elsewhere in {f}: it has {n} bits after it", f = f.name(), n = f.frac)) }
            let b = b.replace('.', "");
            if b.len() != size { return cx.refuse(No::Input, say!("{f} has {n} bits, and these are {m}", f = f.name(), n = size, m = b.len())) }
            b.bytes().fold(Int::from(0i64), |n, c| &n.shl(1) + &Int::from((c - b'0') as i64))
        }
        Some(Word::Hex(n, digits)) => {
            if digits > size.div_ceil(4) || n.bits() > size { return cx.refuse(No::Input, say!("{f} has {n} bits, and these are more", f = f.name(), n = size)) }
            n
        }
        Some(Word::Whole(n)) => {
            let [lo, hi] = f.ends();
            // 40000 in a signed word of 16 bits is a word that was read without its sign
            if !f.holds(&n) && (n.is_neg() || n.bits() > size) { return cx.refuse(No::Input, say!("The stored numbers of {f} go from {lo} to {hi}", f = f.name(), lo = lo.to_string(), hi = hi.to_string())) }
            n
        }
        None => return cx.refuse(No::Input, "This needs the stored word: bits such as 10110100, hexadecimal such as 0x0CCD, or a whole number"),
    };
    let n = f.wrap(&n);
    let v = f.value(&n);
    if n.is_neg() { cx.note("The first bit is 1, so the number is below 0 (two's complement)") }
    findings("FromFixed", a, format!("The word stands for {} in {}", decimal(&v), f.name()), vec![row("Value", decimal(&v)), row("As a fraction", v.to_string()), row("Stored number", n.to_string()), row("Bits", f.pattern(&n, true)), row("Hexadecimal", f.hex(&n)), row("Format", f.both())])
}

// ---------- a picture of the bits ----------
/// Every bit in its box, with what it counts below. The point is a line between two boxes.
pub fn picture(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, f) = (number(cx, &a[0])?, kept(cx, &a[1])?);
    if f.bits > 32 { return cx.refuse(No::Unsupported, "The picture has room for words of up to 32 bits") }
    let Some(n) = round(&steps(&x, &f), "nearest").filter(|n| f.holds(n)) else { return cx.refuse(No::Undefined, say!("{x} does not fit into {f}", x = decimal(&x), f = f.name())) };
    cx.spend(2000)?;
    let bits = f.pattern(&n, false);
    let row_of = 8i64;
    let rows = (f.bits + row_of - 1) / row_of;
    let mut p = Picture::new([-0.2, row_of as f64 + 0.2], [-1.75 * rows as f64 + 0.35, 1.45]);
    for (k, c) in bits.bytes().enumerate() {
        let (r, col) = (k as i64 / row_of, k as i64 % row_of);
        let (x, y) = (col as f64, -1.75 * r as f64);
        let w = f.bits - 1 - k as i64 - f.frac;
        let sign = f.signed && k == 0;
        let weight = if w >= 0 { if w < 14 { (1i64 << w).to_string() } else { format!("2^{w}") } } else if w > -10 { format!("1/{}", 1i64 << -w) } else { format!("2^{w}") };
        let weight = if sign { format!("-{weight}") } else { weight };
        let one = c == b'1';
        if one { p = p.area([[x, y], [x + 1.0, y], [x + 1.0, y + 1.0], [x, y + 1.0]], if sign { "tint4" } else { "tint1" }) }
        p = p.line([[x, y], [x + 1.0, y], [x + 1.0, y + 1.0], [x, y + 1.0], [x, y]], "faint", 1.0)
            .text([x + 0.5, y + 0.5], if one { "1" } else { "0" }, if one { "ink" } else { "dim" }, 0)
            .text([x + 0.5, y - 0.24], weight, "dim", 0);
    }
    if f.frac > 0 && f.frac < f.bits {
        // Before the first box after the point; at the end of a row it stands behind the last one
        let at = f.bits - f.frac;
        let (r, col) = if at % row_of == 0 { (at / row_of - 1, row_of) } else { (at / row_of, at % row_of) };
        let y = -1.75 * r as f64;
        p = p.line([[col as f64, y - 0.12], [col as f64, y + 1.12]], "bad", 4.0);
    }
    let v = f.value(&n);
    p = p.text([0.0, 1.25], format!("{} stored as {n}", decimal(&v)), "ink", 1);
    Ok(Out::Done(p.say(say!("The {b} bits of {v} in {f}: {bits}. Below each bit stands what it counts; the thick line is the point", b = f.bits, v = decimal(&v), f = f.name(), bits = f.pattern(&n, true))).done()))
}
pub fn all_ways(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, f) = (number(cx, &a[0])?, kept(cx, &a[1])?);
    let raw = steps(&x, &f);
    let mut v = vec![vec!["rounded".into(), "stored".into(), "value".into(), "error".into()]];
    for (name, says) in WAYS {
        let Some(n) = round(&raw, name) else { continue };
        if !f.holds(&n) { return cx.refuse(No::Undefined, say!("{x} does not fit into {f}", x = decimal(&x), f = f.name())) }
        v.push(vec![says.into(), n.to_string(), decimal(&f.value(&n)), decimal(&(&f.value(&n) - &x))]);
    }
    cx.note(say!("{x} is {n} steps of {f}, and the ways differ in which whole number they take", x = decimal(&x), n = decimal(&raw), f = f.name()));
    grid(v)
}

// ---------- sums and products ----------
/// `0.75 + 0.5`, `0.5 * -0.25`, `127 + 1`: {"+", 3/4, 1/2}
pub fn read_sum(t: &str) -> Option<Expr> {
    let t = fold(t.trim()).replace(['\u{2212}', '\u{2013}'], "-").replace(['\u{d7}', '\u{b7}'], "*").replace(" times ", " * ").replace(" plus ", " + ").replace(" minus ", " - ").replace(" x ", " * ");
    // "add 1 to 255"
    let t = match t.strip_prefix("add ") { Some(r) => r.replacen(" to ", " + ", 1).replacen(" and ", " + ", 1), None => t };
    let at = t.char_indices().skip(1).find(|(k, c)| matches!(c, '+' | '*') || *c == '-' && !t[..*k].trim_end().ends_with(['+', '*', 'e']))?;
    let num = |t: &str| { let t = t.trim(); unit::exact(t.strip_prefix('(').and_then(|t| t.strip_suffix(')')).unwrap_or(t)) };
    let (x, y) = (num(&t[..at.0])?, num(&t[at.0 + 1..])?);
    Some(Expr::list(vec![s(at.1.to_string()), x, y]))
}
pub fn is_sum(e: &Expr) -> bool {
    e.is_list() && matches!(e.args(), [o, x, y] if matches!(o.as_str(), Some("+" | "-" | "*")) && format::exact(x).is_some() && format::exact(y).is_some())
}
pub fn said_sum(e: &Expr) -> String {
    match e.args() { [o, x, y] => format!("{} {} {}", said_number(x), o.as_str().unwrap_or("+"), said_number(y)), _ => e.to_string() }
}
pub fn said_number(e: &Expr) -> String {
    format::exact(e).map_or_else(|| e.to_string(), |r| decimal(&r))
}
/// Both numbers as they are stored: a number that does not fit cannot be added.
fn pair(cx: &mut Cx, a: &[Expr]) -> R<(&'static str, Int, Int, Format)> {
    let f = kept(cx, &a[1])?;
    let [o, x, y] = a[0].args() else { return cx.refuse(No::Input, "This needs two numbers, such as 0.75 + 0.5") };
    let mut v = vec![];
    for e in [x, y] {
        let x = number(cx, e)?;
        let raw = steps(&x, &f);
        let n = round(&raw, "nearest").filter(|n| f.holds(n));
        let Some(n) = n else { return cx.refuse(No::Undefined, say!("{x} does not fit into {f} to begin with", x = decimal(&x), f = f.name())) };
        if !raw.is_int() { cx.note(say!("{x} is stored as {v}", x = decimal(&x), v = decimal(&f.value(&n)))) }
        v.push(n);
    }
    let o = match o.as_str() { Some("+") => "+", Some("-") => "-", Some("*") => "*", _ => return cx.refuse(No::Input, "This adds, subtracts and multiplies: +, - or *") };
    let y = v.pop().unwrap_or_default();
    Ok((o, v.pop().unwrap_or_default(), y, f))
}
/// What comes out before it is put back into the word, in steps of the word.
fn exact(o: &str, x: &Int, y: &Int, f: &Format) -> Rat {
    match o { "+" => Rat::from(x + y), "-" => Rat::from(x - y), _ => &Rat::from(x * y) * &f.step() }
}
pub fn arithmetic(cx: &mut Cx, a: &[Expr]) -> R {
    let (o, x, y, f) = pair(cx, a)?;
    let r = exact(o, &x, &y, &f);
    let n = round(&r, "nearest").unwrap_or_default();
    let true_value = &r * &f.step();
    let (sat, wrapped) = (f.clamp(&n), f.wrap(&n));
    let text = format!("{} {} {}", decimal(&f.value(&x)), if o == "*" { "\u{d7}" } else { o }, decimal(&f.value(&y)));
    let mut v = vec![row("Stored numbers", format!("{x} and {y}"))];
    if o == "*" {
        let wide = Format { bits: (2 * f.bits).min(128), frac: 2 * f.frac, ..f };
        v.push(row("Product of the stored numbers", format!("{}, with {} bits after the point", &x * &y, wide.frac)));
        if f.frac > 0 { v.push(row("Shifted back by", format!("{} bits", f.frac))) }
        if !r.is_int() { v.push(row("A plain shift, which rounds down, gives", decimal(&f.value(&f.clamp(&r.floor()))))) }
    }
    if f.holds(&n) {
        let end = f.value(&n);
        v.extend([row("Result as it is stored", format!("{n} (hex {})", f.hex(&n))), row("Bits", f.pattern(&n, true)), row("Value", decimal(&end)), rule("Overflow", Expr::bool(false))]);
        let off = &end - &true_value;
        if !off.is_zero() { v.push(row("Error of rounding the product", decimal(&off))) }
        return findings("FixedArithmetic", a, format!("{text} = {} in {}{}", decimal(&end), f.name(), if off.is_zero() { ", without overflow" } else { ", rounded and without overflow" }), v);
    }
    v.extend([row("Result would be", format!("{} ({n} stored)", decimal(&true_value))), rule("Overflow", Expr::bool(true)), row("Saturated", format!("{} (hex {})", decimal(&f.value(&sat)), f.hex(&sat))), row("Wrapped around", format!("{} (hex {})", decimal(&f.value(&wrapped)), f.hex(&wrapped)))]);
    cx.note("Saturated means that the value stops at the end of the range, as signal processors can do. Wrapped means that the bits which do not fit are lost, as in the ordinary arithmetic of processors. In C the overflow of a signed int has no result that one can rely on");
    findings("FixedArithmetic", a, format!("{text} overflows {}, whose range is {} to {}. Wrapped around it gives {}, saturated {}", f.name(), decimal(&f.range()[0]), decimal(&f.range()[1]), decimal(&f.value(&wrapped)), decimal(&f.value(&sat))), v)
}
/// The sum written out bit by bit with its carries, or a product with the bits that are cut off.
pub fn working(cx: &mut Cx, a: &[Expr]) -> R {
    let (o, x, y, f) = pair(cx, a)?;
    let line = |name: &str, bits: String, n: &Int, v: &Rat| vec![name.to_string(), bits, n.to_string(), decimal(v)];
    let mut rows = vec![vec!["".into(), "bits".into(), "stored".into(), "value".into()], line("first", f.pattern(&x, true), &x, &f.value(&x))];
    let one = Int::from(1i64);
    if o == "*" {
        let wide = Format { bits: 2 * f.bits, frac: 2 * f.frac, ..f };
        rows.push(line("second", f.pattern(&y, true), &y, &f.value(&y)));
        let p = &x * &y;
        rows.push(line("product, twice as long", wide.pattern(&p, true), &p, &wide.value(&p)));
        if f.frac > 0 {
            let half = &p + &one.shl(f.frac as usize - 1);
            rows.push(line("half a step added, to round", wide.pattern(&half, true), &half, &wide.value(&half)));
        }
    } else {
        // Subtracting is adding the opposite: all bits turned, and one more
        let z = if o == "-" { -&y } else { y.clone() };
        rows.push(line(if o == "-" { "second, turned to its opposite" } else { "second" }, f.pattern(&z, true), &z, &f.value(&z)));
        let (mut carry, mut marks) = (false, vec![' '; f.bits as usize + 1]);
        let bit = |n: &Int, k: usize| if n.is_neg() { (n + &one.shl(f.bits as usize + 1)).bit(k) } else { n.bit(k) };
        for k in 0..f.bits as usize {
            carry = [bit(&x, k), bit(&z, k), carry].iter().filter(|b| **b).count() > 1;
            if carry { marks[f.bits as usize - 1 - k] = '1' }
        }
        let carries: String = marks.iter().map(|c| if *c == '1' { '1' } else { '\u{b7}' }).collect();
        rows.insert(1, vec!["carried".into(), carries, "".into(), "".into()]);
    }
    let r = exact(o, &x, &y, &f);
    let n = round(&r, "nearest").unwrap_or_default();
    let w = f.wrap(&n);
    rows.push(line("what the word keeps", f.pattern(&w, true), &w, &f.value(&w)));
    if !f.holds(&n) {
        let c = f.clamp(&n);
        rows.push(line("saturated instead", f.pattern(&c, true), &c, &f.value(&c)));
        cx.note(if f.signed && o != "*" { "Both numbers have the same sign and the sum has the other one: that is how an overflow shows" } else { "A bit that counts was lost in front, so the result has overflowed" });
    }
    grid(rows)
}
pub fn product_format(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, g) = (kept(cx, &a[0])?, kept(cx, &a[1])?);
    let signed = f.signed || g.signed;
    let r = Format { signed, bits: f.bits + g.bits, frac: f.frac + g.frac };
    format::shorter(cx, r.bits)?;
    cx.note(say!("The lengths add up, and so do the bits after the point: {f} times {g} needs {n} bits, {m} of them after the point. {last}", f = f.name(), g = g.name(), n = r.bits, m = r.frac, last = if f.signed && g.signed { "Only the smallest number times the smallest needs the topmost bit" } else { "Nothing is lost then" }));
    Ok(Out::Done(r.expr()))
}
pub fn sum_format(cx: &mut Cx, a: &[Expr]) -> R {
    let f = kept(cx, &a[0])?;
    let Some(n) = a[1].as_i64().filter(|n| *n >= 1) else { return cx.refuse(No::Input, "How many values are added? This needs a whole number from 1 on") };
    let more = 64 - ((n - 1) as u64).leading_zeros() as i64;
    let r = Format { bits: f.bits + more, ..f };
    format::shorter(cx, r.bits)?;
    cx.note(say!("Adding {n} values makes the sum up to {n} times as large, which needs {more} more bits in front. Then no sum of them can overflow", n, more));
    Ok(Out::Done(r.expr()))
}
/// One turn of a sine as whole numbers, to be copied into a program.
pub fn sine(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(n) = a[0].as_i64().filter(|n| (1..=4096).contains(n)) else { return cx.refuse(No::Input, "A table has 1 to 4096 entries") };
    let f = kept(cx, &a[1])?;
    if f.bits > 32 { return cx.refuse(No::Unsupported, "Tables are made here for words of up to 32 bits") }
    if !f.signed { return cx.refuse(No::Input, "A sine goes below 0, so the format needs a sign") }
    cx.spend(200 * n as u64)?;
    let top = f.ends()[1].to_f64();
    let scale = f.step().recip().to_f64();
    let v = (0..n).map(|k| ((std::f64::consts::TAU * k as f64 / n as f64).sin() * scale + 0.5).floor().clamp(-top - 1.0, top) as i64).map(Expr::from).collect();
    cx.note(say!("One turn, beginning at 0. The top, 1, does not fit into every format and is then the largest number, {t}", t = f.ends()[1].to_string()));
    Ok(Out::Done(Expr::list(v)))
}
