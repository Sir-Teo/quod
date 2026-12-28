//! Formats with a fixed point: how they are written, what fits into them and how a number is rounded into one.
use quod_area::{fold, say, unit, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::{Int, Rat};

/// The longest word. Everything here is exact, so this is no limit of the arithmetic but of what processors have.
const LONGEST: i64 = 64;
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Format { pub signed: bool, pub bits: i64, pub frac: i64 }

pub fn s(t: impl Into<String>) -> Expr {
    Expr::str(t)
}
pub fn rule(name: &str, v: Expr) -> Expr {
    Expr::call("Rule", vec![s(name), v])
}
pub fn row(name: &str, v: impl Into<String>) -> Expr {
    rule(name, s(v))
}
pub fn findings(call: &str, a: &[Expr], says: String, more: Vec<Expr>) -> R {
    Ok(Out::Done(Expr::call("Findings", vec![Expr::call("Hold", vec![Expr::call(call, a.to_vec())]), Expr::list([row("Says", says)].into_iter().chain(more).collect())])))
}
pub fn grid(rows: Vec<Vec<String>>) -> R {
    Ok(Out::Done(Expr::call("Grid", vec![Expr::list(rows.into_iter().map(|r| Expr::list(r.into_iter().map(s).collect())).collect())])))
}
pub fn two(n: i64) -> Rat {
    Rat::from(2).pow(n)
}
fn capital(t: String) -> String {
    let mut c = t.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

impl Format {
    pub fn expr(&self) -> Expr {
        Expr::call("FixedFormat", vec![s(if self.signed { "signed" } else { "unsigned" }), self.bits.into(), self.frac.into()])
    }
    pub fn step(&self) -> Rat {
        two(-self.frac)
    }
    /// The smallest and the largest whole number that the word holds.
    pub fn ends(&self) -> [Int; 2] {
        let one = Int::from(1i64);
        if self.signed { let half = one.shl(self.bits as usize - 1); [-&half, &half - &one] } else { [Int::from(0i64), &one.shl(self.bits as usize) - &one] }
    }
    pub fn range(&self) -> [Rat; 2] {
        self.ends().map(|n| &Rat::from(n) * &self.step())
    }
    /// The same bits, wrapped around: what is left of a number when only this many bits are kept.
    pub fn wrap(&self, n: &Int) -> Int {
        let all = Int::from(1i64).shl(self.bits as usize);
        let r = n.div_floor(&all).1;
        if self.signed && r > self.ends()[1] { &r - &all } else { r }
    }
    pub fn clamp(&self, n: &Int) -> Int {
        let [lo, hi] = self.ends();
        n.clone().clamp(lo, hi)
    }
    pub fn holds(&self, n: &Int) -> bool {
        self.clamp(n) == *n
    }
    pub fn value(&self, n: &Int) -> Rat {
        &Rat::from(n.clone()) * &self.step()
    }
    /// The bits as they are stored, with the point where it is thought to be.
    pub fn pattern(&self, n: &Int, point: bool) -> String {
        let n = if n.is_neg() { n + &Int::from(1i64).shl(self.bits as usize) } else { n.clone() };
        let mut t: String = (0..self.bits as usize).rev().map(|k| if n.bit(k) { '1' } else { '0' }).collect();
        if point && self.frac > 0 && self.frac < self.bits { t.insert((self.bits - self.frac) as usize, '.') }
        t
    }
    pub fn hex(&self, n: &Int) -> String {
        let t = self.pattern(n, false);
        let t = format!("{t:0>w$}", w = t.len().div_ceil(4) * 4);
        t.as_bytes().chunks(4).map(|c| c.iter().fold(0, |a, b| 2 * a + (b - b'0') as u32)).filter_map(|d| char::from_digit(d, 16)).collect::<String>().to_uppercase()
    }
    /// The names in both ways of counting: with the sign bit among the digits before the point (ARM), and without it (TI).
    pub fn names(&self) -> [String; 2] {
        let (m, n) = (self.bits - self.frac, self.frac);
        if self.signed { [format!("Q{m}.{n}"), format!("Q{}.{n}", m - 1)] } else { [format!("UQ{m}.{n}"), format!("UQ{m}.{n}")] }
    }
    pub fn both(&self) -> String {
        let [arm, ti] = self.names();
        if !self.signed { arm } else if self.frac == 0 { format!("a whole number, or {arm}") } else if self.frac >= self.bits { format!("{arm} with the sign counted") } else { format!("{arm} with the sign counted (ARM), {ti} without it (TI)") }
    }
    pub fn name(&self) -> String {
        if self.frac == 0 && [8, 16, 32, 64].contains(&self.bits) { format!("{}int{}", if self.signed { "" } else { "u" }, self.bits) } else { self.names()[0].clone() }
    }
}
pub fn of(e: &Expr) -> Option<Format> {
    let [sign, bits, frac] = e.args_of("FixedFormat")? else { return None };
    let signed = match sign.as_str()? { "signed" => true, "unsigned" => false, _ => return None };
    Format { signed, bits: bits.as_i64()?, frac: frac.as_i64()? }.fine()
}
impl Format {
    fn fine(self) -> Option<Format> {
        ((1 + self.signed as i64..=LONGEST).contains(&self.bits) && (-LONGEST..=2 * LONGEST).contains(&self.frac)).then_some(self)
    }
}
pub fn is(e: &Expr) -> bool {
    of(e).is_some()
}
pub fn said(e: &Expr) -> String {
    of(e).map_or_else(|| e.to_string(), |f| format!("{} ({} bits, {}, {} of them after the point)", f.name(), f.bits, if f.signed { "signed" } else { "unsigned" }, f.frac))
}
pub fn build(cx: &mut Cx, a: &[Expr]) -> R {
    let f = Expr::call("FixedFormat", a.to_vec());
    if is(&f) { Ok(Out::Done(f)) } else { cx.refuse(No::Input, "A format is \"signed\" or \"unsigned\", has 1 to 64 bits, 2 at least with a sign, and says how many of them stand after the point: FixedFormat[\"signed\", 16, 15]") }
}

// ---------- how formats are written ----------
fn whole(t: &str) -> Option<i64> {
    if t.is_empty() || t.len() > 3 { None } else { t.parse().ok().filter(|_| t.bytes().all(|b| b.is_ascii_digit())) }
}
/// Q15, Q1.15, uq8.8, sfix16_en15, int8, ap_fixed<16,1>, fixdt(1,16,15)
fn sign_word(t: &str) -> Option<Format> {
    let (signed, q) = match t.strip_prefix("uq") { Some(q) => (false, q), None => (true, t.strip_prefix("sq").or(t.strip_prefix('q')).unwrap_or("")) };
    let q = q.trim_start_matches([' ', '(']).trim_end_matches(')');
    let words = [8, 16, 32, 64];
    if let Some((m, n)) = q.split_once(['.', '_', ',']).and_then(|(m, n)| Some((whole(m)?, whole(n.trim())?))) {
        // Q1.15 counts the sign, Q0.15 does not, and both have 16 bits. The naming that makes a usual word is taken; where
        // neither does, the sign is counted
        let bits = if signed && !words.contains(&(m + n)) && (words.contains(&(m + n + 1)) || m == 0) { m + n + 1 } else { m + n };
        return Format { signed, bits, frac: n }.fine();
    }
    if let Some(n) = whole(q) { return Format { signed, bits: words.into_iter().find(|w| *w >= n + signed as i64)?, frac: n }.fine() }
    for (head, signed) in [("sfix", true), ("ufix", false)] {
        let Some(r) = t.strip_prefix(head) else { continue };
        let (w, n) = r.split_once("_en").map_or((r, "0"), |x| x);
        return Format { signed, bits: whole(w)?, frac: whole(n)? }.fine();
    }
    if let Some(r) = t.strip_prefix("fixdt(").and_then(|r| r.strip_suffix(')')) {
        let v: Vec<i64> = r.split(',').map(|x| whole(x.trim())).collect::<Option<_>>()?;
        let [sign @ 0..=1, bits, frac] = v[..] else { return None };
        return Format { signed: sign == 1, bits, frac }.fine();
    }
    for (head, signed) in [("ap_fixed<", true), ("ap_ufixed<", false)] {
        // The second number counts what stands before the point, with the sign
        let Some((w, i)) = t.strip_prefix(head).and_then(|r| r.strip_suffix('>')?.split_once(',')) else { continue };
        let (w, i) = (whole(w.trim())?, whole(i.trim())?);
        return Format { signed, bits: w, frac: w - i }.fine();
    }
    let t = t.trim_end_matches("_t");
    let (signed, r) = match t.strip_prefix("uint") { Some(r) => (false, r), None => (true, t.strip_prefix("int")?) };
    whole(r).filter(|w| words.contains(w)).map(|bits| Format { signed, bits, frac: 0 })
}
/// "signed 12 bit number with 8 bits after the point", "16 bits, 8 of them fractional", "8 fractional bits"
fn in_words(t: &str) -> Option<Format> {
    let t = t.replace(['-', ','], " ").replace("after the binary point", "frac").replace("after the decimal point", "frac").replace("after the point", "frac").replace("behind the point", "frac");
    let (mut sign, mut n, mut w) = (None, vec![], t.split_whitespace().peekable());
    let mut fixed = false;
    while let Some(x) = w.next() {
        match x {
            "signed" => sign = Some(true),
            "unsigned" => sign = Some(false),
            "fixed" | "point" => fixed = true,
            "a" | "an" | "the" | "number" | "numbers" | "integer" | "integers" | "format" | "word" | "words" | "with" | "and" | "of" | "them" | "which" | "are" | "has" | "having" | "total" | "in" | "binary" | "two's" | "twos" | "complement" => {}
            x => {
                let (d, tail) = x.split_at(x.find(|c: char| !c.is_ascii_digit()).unwrap_or(x.len()));
                let d = whole(d)?;
                let mut part = match tail { "" | "bit" | "bits" => false, "b" => false, _ => return None };
                while let Some(y) = w.peek() {
                    match *y { "bit" | "bits" | "of" | "them" | "are" => {} "frac" | "fractional" | "fraction" => part = true, _ => break }
                    w.next();
                }
                n.push((d, part));
            }
        }
    }
    let part = |p| { let mut v = n.iter().filter(|x| x.1 == p); let x = v.next().map(|x| x.0); if v.next().is_some() { None } else { Some(x) } };
    let (bits, frac) = (part(false)?, part(true)?);
    let signed = sign.unwrap_or(true);
    match (bits, frac) {
        (Some(bits), Some(frac)) => Format { signed, bits, frac }.fine(),
        // Without a word about the length it is that of a usual processor, as for Q8
        (None, Some(n)) => Format { signed, bits: [16, 32, 64].into_iter().find(|w| *w > n)?, frac: n }.fine(),
        // "8 bit" alone may be a colour or a sound: a whole number needs its sign named
        (Some(bits), None) if sign.is_some() && !fixed => Format { signed, bits, frac: 0 }.fine(),
        _ => None,
    }
}
pub fn read(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let t = ["the ", "a ", "an ", "format "].iter().fold(t.as_str(), |t, w| t.strip_prefix(w).unwrap_or(t));
    let t = [" format", " number", " numbers", " integer", " notation", " fixed point", " fixed-point"].iter().fold(t.trim(), |t, w| t.strip_suffix(w).unwrap_or(t));
    sign_word(t).or_else(|| in_words(t)).map(|f| f.expr())
}
/// A format alone is a question. Q3 is a quarter of a year or a part of some data, and "int" needs its bits.
pub fn alone(t: &str) -> Option<Expr> {
    let low = fold(t.trim());
    if matches!(low.as_str(), "q1" | "q2" | "q3" | "q4") { return None }
    read(t).map(|f| Expr::call("FormatFacts", vec![f]))
}
pub fn is_facts(e: &Expr) -> bool {
    e.args_of("FormatFacts").is_some()
}

// ---------- numbers ----------
/// A machine number stands for the decimal that people see, so 0.1 is a tenth.
/// Numbers that no format holds: pi, e, sqrt(2), 1/sqrt(2), pi/4
pub fn read_endless(t: &str) -> Option<Expr> {
    let t = fold(t.trim()).replace("square root of ", "sqrt ").replace("root of ", "sqrt ").replace('\u{221a}', "sqrt ").replace('\u{3c0}', "pi");
    let whole = |t: &str| t.trim().parse::<i64>().ok().filter(|n| (1..=1_000_000).contains(n)).map(Expr::from);
    let base = |t: &str| {
        let t = t.trim();
        let e = match t { "pi" => Expr::sym("Pi"), "e" => Expr::sym("E"), _ => Expr::call("Sqrt", vec![whole(t.strip_prefix("sqrt")?.trim().trim_start_matches('(').trim_end_matches(')'))?]) };
        Some(e)
    };
    let e = match t.split_once('/') {
        Some((a, b)) => match whole(b) { Some(n) => Expr::call("Times", vec![base(a)?, Expr::call("Power", vec![n, Expr::from(-1)])]), None => Expr::call("Times", vec![whole(a)?, Expr::call("Power", vec![base(b)?, Expr::from(-1)])]) },
        None => base(&t).or_else(|| { let (k, r) = t.split_once(['*', ' '])?; Some(Expr::call("Times", vec![whole(k)?, base(r)?])) })?,
    };
    Some(e).filter(is_endless)
}
pub fn is_endless(e: &Expr) -> bool {
    exact(e).is_none() && e.any(&mut |t| t.is_sym("Pi") || t.is_sym("E") || t.head_name() == Some("Sqrt") || t.head_name() == Some("Power")) && !e.any(&mut |t| t.as_sym().is_some_and(|s| !matches!(s.name(), "Pi" | "E" | "Sqrt" | "Times" | "Power")))
}
pub fn exact(e: &Expr) -> Option<Rat> {
    e.as_rat().or_else(|| e.as_real().filter(|x| x.is_finite()).and_then(|x| Rat::parse(&format!("{x}"))))
}
pub fn number(cx: &mut Cx, e: &Expr) -> R<Rat> {
    if let Some(r) = exact(e) { return Ok(r) }
    // Sqrt[2] and Pi: 200 bits after the point, far more than the longest word has
    let fine = two(200);
    let v = cx.value(&Expr::call("Round", vec![Expr::call("Times", vec![e.clone(), Expr::rat(fine.clone())])]))?;
    match v.as_int() {
        Some(n) => Ok(&Rat::from(n.clone()) / &fine),
        None => cx.refuse(No::Input, "This needs a number, such as 0.1 or 3/4"),
    }
}
/// All digits of a fraction whose denominator is a power of two or ten, shortened where there are more than anybody reads.
pub fn decimal(r: &Rat) -> String {
    let exact = (0..=20u64).find(|k| (&Rat::from(Int::from(10i64).pow(*k)) * r).is_int());
    let (k, more) = match exact { Some(k) => (k, ""), None => ((12 - r.to_f64().abs().max(1e-30).log10().floor() as i64).clamp(6, 40) as u64, "\u{2026}") };
    let n = (&Rat::from(Int::from(10i64).pow(k)) * &r.abs()).floor().to_string();
    let n = format!("{n:0>w$}", w = k as usize + 1);
    let (a, b) = n.split_at(n.len() - k as usize);
    format!("{}{a}{}{b}{more}", if r.is_neg() { "-" } else { "" }, if b.is_empty() { "" } else { "." })
}
pub fn figure(r: &Rat) -> String {
    quod_area::forms::figure(r.to_f64())
}
pub const WAYS: [(&str, &str); 5] = [
    ("nearest", "to the nearest, a half goes up"),
    ("even", "to the nearest, a half goes to the even one"),
    ("away", "to the nearest, a half goes away from 0"),
    ("floor", "down, as a shift to the right does"),
    ("zero", "towards 0, as a conversion in C does"),
];
/// A number of steps made whole.
pub fn round(x: &Rat, way: &str) -> Option<Int> {
    let half = Rat::frac(1, 2);
    Some(match way {
        "nearest" => (x + &half).floor(),
        "floor" => x.floor(),
        "zero" => if x.is_neg() { -(-x).floor() } else { x.floor() },
        "away" => if x.is_neg() { -(&-x + &half).floor() } else { (x + &half).floor() },
        "even" => { let n = (x + &half).floor(); if (x + &half).is_int() && !n.is_even() { &n - &Int::from(1i64) } else { n } }
        _ => return None,
    })
}
pub fn way<'e>(cx: &Cx, e: &'e Expr) -> R<&'e str> {
    match e.as_str().filter(|w| WAYS.iter().any(|x| x.0 == *w)) { Some(w) => Ok(w), None => cx.refuse(No::Input, "Rounding is one of \"nearest\", \"even\", \"away\", \"floor\" and \"zero\"") }
}
pub fn format(cx: &Cx, e: &Expr) -> R<Format> {
    match of(e) { Some(f) => Ok(f), None => cx.refuse(No::Input, "A format is written as Q1.15, as uint8, or as FixedFormat[\"signed\", 16, 15]") }
}
pub fn shorter(cx: &Cx, bits: i64) -> R<()> {
    if bits <= LONGEST { Ok(()) } else { cx.refuse(No::Unsupported, say!("That needs {bits} bits, and formats here have up to {most}", bits, most = LONGEST)) }
}

// ---------- what a format holds ----------
pub fn facts(cx: &mut Cx, a: &[Expr]) -> R {
    let f = format(cx, &a[0])?;
    let [lo, hi] = f.range();
    let step = f.step();
    if f.signed && f.frac > 0 && f.frac < f.bits { cx.note(say!("Two names are in use. {names}. The word is the same", names = capital(f.both()))) }
    let largest = [&f.ends()[0], &f.ends()[1]].map(|n| f.hex(n));
    let mut v = vec![row("Smallest", format!("{} (stored as {})", decimal(&lo), largest[0])), row("Largest", format!("{} (stored as {})", decimal(&hi), largest[1])), row("Step", format!("{}{}", decimal(&step), if f.frac > 0 { format!(" = 1/{}", step.recip()) } else { String::new() })), row("Rounding is off by at most", decimal(&(&step * &Rat::frac(1, 2)))), rule("Bits", f.bits.into()), rule("Bits after the point", f.frac.into()), row("How many values", Int::from(1i64).shl(f.bits as usize).to_string()), row("Names", f.both())];
    if f.frac == 0 { v.remove(3); }
    if f.frac > 0 { v.push(row("Decimal places it is good for", format!("about {}", (f.frac as f64 * 2f64.log10()).floor() as i64))) }
    findings("FormatFacts", a, format!("{} goes from {} to {} in steps of {}", f.name(), decimal(&lo), decimal(&hi), decimal(&step)), v)
}
/// Bits before the point so that both ends fit after rounding.
pub fn fitting(lo: &Rat, hi: &Rat, bits: i64, signed: bool) -> Option<Format> {
    (-LONGEST..=bits + 32).rev().map(|frac| Format { signed, bits, frac }).find(|f| [lo, hi].iter().all(|x| round(&(*x / &f.step()), "nearest").is_some_and(|n| f.holds(&n))))
}
/// A largest size, or a list of two ends.
fn span(cx: &mut Cx, e: &Expr) -> R<[Rat; 2]> {
    if e.is_list() {
        let [a, b] = e.args() else { return cx.refuse(No::Input, "A range has two ends, such as {-10, 10}") };
        let (a, b) = (number(cx, a)?, number(cx, b)?);
        return Ok(if a <= b { [a, b] } else { [b, a] });
    }
    let x = number(cx, e)?.abs();
    Ok([-&x, x])
}
pub fn choose(cx: &mut Cx, a: &[Expr]) -> R {
    let [lo, hi] = span(cx, &a[0])?;
    let bits = a[1].as_i64().filter(|b| (2..=LONGEST).contains(b));
    let Some(bits) = bits else { return cx.refuse(No::Input, "A word has 2 to 64 bits") };
    if lo.is_zero() && hi.is_zero() { return cx.refuse(No::Input, "Say how large the values become: only 0 fits into every format") }
    let signed = lo.is_neg();
    let Some(f) = fitting(&lo, &hi, bits, signed) else { return cx.refuse(No::Undefined, "No format of this length reaches so far") };
    cx.note(say!("It holds all from {a} to {b} and is the finest that does: its step is {s}. {n}", a = decimal(&lo), b = decimal(&hi), s = decimal(&f.step()), n = capital(f.both())));
    if !a[0].is_list() { cx.note("The values are taken to lie on both sides of 0. For values that are never below 0 give the range, such as {0, 5}") }
    Ok(Out::Done(f.expr()))
}
pub fn read_span(t: &str) -> Option<Expr> {
    let low = fold(t.trim()).replace('\u{2212}', "-");
    let t = ["values ", "between ", "from ", "up to ", "+-", "+/-", "\u{b1}", "plus minus "].iter().fold(low.as_str(), |t, w| t.strip_prefix(w).unwrap_or(t));
    for w in [" to ", " and ", " .. "] { if let Some((a, b)) = t.split_once(w) { return Some(Expr::list(vec![unit::exact(a.trim())?, unit::exact(b.trim())?])) } }
    unit::exact(t.trim()).filter(|e| e.as_rat().is_some_and(|r| !r.is_neg()))
}
pub fn is_span(e: &Expr) -> bool {
    exact(e).is_some() || e.is_list() && e.len() == 2 && e.args().iter().all(|x| exact(x).is_some())
}
pub fn needed(cx: &mut Cx, a: &[Expr]) -> R {
    let ([lo, hi], step) = (span(cx, &a[0])?, number(cx, &a[1])?);
    if !(step > Rat::zero()) { return cx.refuse(No::Input, "The step has to be above 0") }
    let frac = (-LONGEST..=2 * LONGEST).find(|n| two(-n) <= step).unwrap_or(0);
    let signed = lo.is_neg();
    let f = (1 + signed as i64..=LONGEST).map(|bits| Format { signed, bits, frac }).find(|f| [&lo, &hi].iter().all(|x| round(&(*x / &f.step()), "nearest").is_some_and(|n| f.holds(&n))));
    let Some(f) = f else { return cx.refuse(No::Undefined, "That needs more than 64 bits") };
    let [a0, b0] = f.range();
    findings("WordLengthFor", a, format!("{} bits, {} of them after the point: {}", f.bits, f.frac, f.name()), vec![rule("Bits", f.bits.into()), row("Range", format!("{} to {}", decimal(&a0), decimal(&b0))), row("Step", decimal(&f.step())), row("Names", f.both())])
}
/// The error of rounding as noise: evenly spread over one step.
pub fn noise(cx: &mut Cx, a: &[Expr]) -> R {
    let f = format(cx, &a[0])?;
    let q = f.step();
    let power = &(&q * &q) * &Rat::frac(1, 12);
    let top = two(f.bits - f.signed as i64 - f.frac);
    // A full swing: half the square of its height, which for an unsigned word is half of the range
    let height = if f.signed { top } else { &top * &Rat::frac(1, 2) };
    let ratio = 10.0 * ((height.to_f64().powi(2) / 2.0) / power.to_f64()).log10();
    cx.note("The error of each value is taken to be anywhere within half a step, with the same chance and independent of the others. For a signal that stands still or repeats that is not so");
    findings("RoundingNoise", a, format!("Rounding to {} adds noise of 0.2887 steps. A full swing is {ratio:.2} dB above it", f.name()), vec![row("Noise (root of the mean square)", quod_area::forms::figure(q.to_f64() / 12f64.sqrt())), row("Noise power", format!("{} (step^2/12)", figure(&power))), row("Full swing to noise", format!("{ratio:.2} dB"))])
}
