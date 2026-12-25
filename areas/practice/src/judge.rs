//! Is a typed answer right, and is it finished?
//!
//! Two questions, asked apart. The value is compared exactly: numbers as fractions, expressions as sums of products of
//! letters, roots and functions with fractions in front. Where that does not reach they are worked out at many places, and
//! an answer is called wrong only with a place where it differs. The form is judged on what was typed, before anything is
//! simplified. What cannot be read is never called wrong.
use crate::dress::{asked, large, sides, undress, unit};
use crate::make::{Exercise, Form, Shape, Want};
use quod_expr::{parse_math, Expr};
use quod_num::{Int, Rat};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Right,
    /// The value is right and the form is not what was asked for.
    Unfinished,
    /// A part of the answer is right, and something is missing.
    Partly,
    Wrong,
    /// It could not be read, or not be compared.
    Unclear,
}
/// The mark and a sentence for the person.
pub type Verdict = (Mark, String);
fn say(m: Mark, t: impl Into<String>) -> Option<Verdict> {
    Some((m, t.into()))
}

// ---------- expressions, compared exactly ----------
/// The letters, roots and functions of a product with their powers. A root of a number is the atom `r` with a number under it
/// that no square divides, and there is one at most.
type Product = (u64, BTreeMap<String, i64>);
/// A sum of products with fractions in front, none of them 0.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Sum(BTreeMap<Product, Rat>);
/// More than that no person types.
const MOST: usize = 400;
impl Sum {
    fn number(r: Rat) -> Sum {
        Sum::one(r, (1, BTreeMap::new()))
    }
    fn one(r: Rat, p: Product) -> Sum {
        Sum(if r.is_zero() { BTreeMap::new() } else { BTreeMap::from([(p, r)]) })
    }
    fn atom(name: String, power: i64) -> Sum {
        Sum::one(Rat::one(), (1, BTreeMap::from([(name, power)])))
    }
    /// The root of a number above 0 that fits.
    fn root(r: &Rat) -> Option<Sum> {
        // √(a/b) = √(a b)/b
        let n = (r.num() * r.den()).to_u64().filter(|n| *n > 0 && *n < 1_000_000_000_000)?;
        let (k, rest) = squares(n);
        Some(Sum::one(Rat::try_new(Int::from(k as i64), r.den().clone())?, (rest, BTreeMap::new())))
    }
    pub fn as_number(&self) -> Option<Rat> {
        match self.0.len() {
            0 => Some(Rat::zero()),
            1 => self.0.iter().next().filter(|(p, _)| p.0 == 1 && p.1.is_empty()).map(|(_, r)| r.clone()),
            _ => None,
        }
    }
    fn add(mut self, o: &Sum, times: &Rat) -> Option<Sum> {
        for (p, r) in &o.0 {
            let v = self.0.remove(p).unwrap_or_else(Rat::zero).try_add(&r.try_mul(times)?)?;
            if !v.is_zero() {
                self.0.insert(p.clone(), v);
            }
        }
        (self.0.len() < MOST).then_some(self)
    }
    fn times(&self, o: &Sum) -> Option<Sum> {
        let mut out = Sum::default();
        for ((m, p), a) in &self.0 {
            for ((n, q), b) in &o.0 {
                let mut all = p.clone();
                for (x, k) in q {
                    let e = all.remove(x).unwrap_or(0) + k;
                    if e != 0 {
                        all.insert(x.clone(), e);
                    }
                }
                let (k, rest) = squares(m.checked_mul(*n).filter(|n| *n < 1_000_000_000_000)?);
                out = out.add(&Sum::one(a.try_mul(b)?.try_mul(&Rat::from(k as i64))?, (rest, all)), &Rat::one())?;
            }
        }
        Some(out)
    }
    fn power(&self, n: i64) -> Option<Sum> {
        if n < 0 {
            // Only one product can be turned over
            let (p, r) = self.0.iter().next().filter(|_| self.0.len() == 1)?;
            // 1/√m = √m/m
            let back = (p.0, p.1.iter().map(|(x, k)| (x.clone(), -k)).collect());
            return Sum::one(r.try_mul(&Rat::from(p.0 as i64))?.recip(), back).power(-n);
        }
        (n <= 60).then_some(())?;
        let mut out = Sum::number(Rat::one());
        for _ in 0..n {
            out = out.times(self)?;
        }
        Some(out)
    }
    /// The highest power of a letter, if it is a sum of powers of this letter alone with whole exponents from 0 on.
    fn degree(&self, x: &str) -> Option<i64> {
        self.0.keys().map(|(r, p)| match p.len() { 0 if *r == 1 => Some(0), 1 if *r == 1 => p.get(x).copied().filter(|k| *k > 0), _ => None }).try_fold(0, |m, k| Some(m.max(k?)))
    }
    fn coefficients(&self, x: &str) -> Option<Vec<Rat>> {
        let mut v = vec![Rat::zero(); self.degree(x).filter(|d| *d < 60)? as usize + 1];
        for ((_, p), r) in &self.0 {
            v[p.get(x).copied().unwrap_or(0) as usize] = r.clone();
        }
        Some(v)
    }
}
/// n = k² r with the largest k.
fn squares(n: u64) -> (u64, u64) {
    let (mut k, mut r, mut p) = (1, n, 2);
    while p * p <= r {
        while r % (p * p) == 0 {
            r /= p * p;
            k *= p;
        }
        p += 1;
    }
    (k, r)
}
pub fn sum(e: &Expr) -> Option<Sum> {
    if let Some(r) = e.as_rat() {
        return Some(Sum::number(r));
    }
    if let Some(x) = e.as_sym() {
        return Some(Sum::atom(x.name().into(), 1));
    }
    let a = e.args();
    match (e.head_name()?, a) {
        ("Plus", _) => a.iter().try_fold(Sum::default(), |s, x| s.add(&sum(x)?, &Rat::one())),
        ("Times", _) => a.iter().try_fold(Sum::number(Rat::one()), |s, x| s.times(&sum(x)?)),
        ("Minus", [x]) => Sum::default().add(&sum(x)?, &Rat::from(-1)),
        ("Subtract", [x, y]) => sum(x)?.add(&sum(y)?, &Rat::from(-1)),
        ("Divide", [x, y]) => sum(x)?.times(&sum(y)?.power(-1)?),
        ("Sqrt", [x]) => power_of(&sum(x)?, &Rat::frac(1, 2)),
        ("Exp", [x]) => exponential(&sum(x)?),
        ("Power", [b, x]) if b.is_sym("E") => exponential(&sum(x)?),
        ("Power", [b, x]) => power_of(&sum(b)?, &sum(x)?.as_number()?),
        (f @ ("Sin" | "Cos" | "Tan" | "Log"), [x]) => Some(Sum::atom(format!("{f} {}", sum(x)?.key()), 1)),
        _ => None,
    }
}
fn power_of(b: &Sum, n: &Rat) -> Option<Sum> {
    if let Some(n) = n.to_i64().filter(|_| n.is_int()) {
        return if n < 0 && b.0.is_empty() { None } else { b.power(n) };
    }
    let r = b.as_number().filter(|r| !r.is_neg() && !r.is_zero())?;
    // 8^(2/3): the root comes out, or it is a square root
    let (p, q) = (n.num().to_i64()?, n.den().to_u64()?);
    let whole = |n: &Int| Some(n.try_root(q)?).filter(|k| k.try_pow(q).as_ref() == Some(n));
    if let (Some(a), Some(b)) = (whole(r.num()), whole(r.den())) {
        return Some(Sum::number(Rat::try_new(a, b)?.try_pow(p)?));
    }
    if q == 2 { Sum::root(&r)?.power(p) } else { None }
}
/// e^(a + b) = e^a e^b, and e^(3 x) is the third power of e^x.
fn exponential(x: &Sum) -> Option<Sum> {
    x.0.iter().try_fold(Sum::number(Rat::one()), |s, (p, r)| {
        let k = r.num().to_i64()?;
        let one = Sum::one(Rat::try_new(Int::from(1), r.den().clone())?, p.clone());
        s.times(&Sum::atom(format!("e^{}", one.key()), k))
    })
}
impl Sum {
    fn key(&self) -> String {
        self.0.iter().map(|((n, p), r)| format!("{r} r{n} {p:?};")).collect()
    }
}
/// The value at a place, for what no `Sum` can hold.
fn at(e: &Expr, places: &dyn Fn(&str) -> Option<f64>) -> Option<f64> {
    if let Some(r) = e.as_rat() {
        return Some(r.to_f64());
    }
    if let Some(x) = e.as_sym() {
        return match x.name() { "Pi" => Some(std::f64::consts::PI), "E" => Some(std::f64::consts::E), n => places(n) };
    }
    let v: Vec<f64> = e.args().iter().map(|a| at(a, places)).collect::<Option<_>>()?;
    let r = match (e.head_name()?, &v[..]) {
        ("Plus", v) => v.iter().sum(),
        ("Times", v) => v.iter().product(),
        ("Minus", [a]) => -a,
        ("Subtract", [a, b]) => a - b,
        ("Divide", [a, b]) => a / b,
        ("Power", [a, b]) => a.powf(*b),
        ("Sqrt", [a]) => a.sqrt(),
        ("Exp", [a]) => a.exp(),
        ("Log", [a]) => a.ln(),
        ("Log", [b, a]) => a.ln() / b.ln(),
        ("Sin", [a]) => a.sin(),
        ("Cos", [a]) => a.cos(),
        ("Tan", [a]) => a.tan(),
        ("Sec", [a]) => 1.0 / a.cos(),
        ("Csc", [a]) => 1.0 / a.sin(),
        ("Cot", [a]) => 1.0 / a.tan(),
        ("Abs", [a]) => a.abs(),
        _ => return None,
    };
    Some(r).filter(|x: &f64| x.is_finite())
}
/// First places that a person can check by hand, then some in no pattern, where two different expressions do not meet by chance.
const PLACES: [f64; 12] = [2.0, 1.0, 3.0, 0.7310585, 1.3717421, 2.2360798, 0.3183098, 3.6787944, -0.4142135, -1.2020569, 1.9318516, -2.6651441];
#[derive(PartialEq, Debug)]
enum Same {
    Yes,
    /// Here they differ: where, the value of what was typed and the value of the answer.
    No(String, f64, f64),
    /// Not to be told.
    Open,
}
fn letters(e: &Expr) -> Vec<&'static str> {
    e.variables().iter().filter_map(|v| v.as_sym()).map(|v| v.name()).collect()
}
/// `drift`: they may differ by a constant.
fn same(typed: &Expr, answer: &Expr, drift: bool) -> Same {
    if let (Some(a), Some(b)) = (sum(typed), sum(answer)) {
        let d = a.add(&b, &Rat::from(-1));
        if d.as_ref().is_some_and(|d| d.0.is_empty() || drift && d.as_number().is_some()) {
            return Same::Yes;
        }
    }
    let of = |k: usize, n: &str| "xynabm".find(n).map(|j| PLACES[(k + 5 * j) % 12]);
    let v: Vec<_> = (0..12).filter_map(|k| Some((k, at(typed, &|n| of(k, n))?, at(answer, &|n| of(k, n))?))).collect();
    let shift = match v.first() { Some((_, a, b)) if drift => a - b, _ => 0.0 };
    match v.iter().find(|(_, a, b)| (a - b - shift).abs() > 1e-9 * (1.0 + a.abs() + b.abs())) {
        Some((k, a, b)) => {
            let mut all = letters(typed);
            all.extend(letters(answer));
            all.sort();
            all.dedup();
            Same::No(all.iter().filter_map(|n| Some(format!("{n} = {}", short(of(*k, n)?)))).collect::<Vec<_>>().join(" and "), *a, *b)
        }
        // An answer with a pole or a root may miss some places
        None if v.len() >= 5 => Same::Yes,
        None => Same::Open,
    }
}
fn short(x: f64) -> String {
    let t = format!("{x:.4}");
    t.trim_end_matches('0').trim_end_matches('.').to_string()
}

// ---------- what people type ----------
/// Signs from other keyboards, as the reader of formulas knows them.
fn plain(t: &str) -> String {
    let t: String = t.trim().chars().map(|c| match c { '−' | '–' | '—' => '-', '⋅' | '·' | '∙' | '×' | '✕' => '*', '÷' => '/', '≤' => '≤', '≥' => '≥', '’' | '′' => '\'', '\u{a0}' | '\u{202f}' | '\u{2009}' | '\t' | '\n' => ' ', c => c }).collect();
    let t = t.replace("<=", "≤").replace("=<", "≤").replace(">=", "≥").replace("=>", "≥").replace("**", "^").replace('\\', "");
    let mut c: Vec<char> = vec![];
    let mut up = false;
    for x in t.chars() {
        let k = "⁰¹²³⁴⁵⁶⁷⁸⁹⁻".chars().position(|s| s == x);
        // 10¹² is one power
        if k.is_some() && !up {
            c.push('^');
        }
        up = k.is_some();
        c.push(k.map_or(x, |k| "0123456789-".as_bytes()[k] as char));
    }
    // 2x3 and 3.2 x 10^5 are products as well, but x2 = 4 behind x1 = 2 is a name
    let name = |k: usize| matches!(c.get(k + 1), Some('1' | '2')) && c[k + 2..].iter().find(|c| **c != ' ') == Some(&'=') && c[..k].contains(&'=') && c[..k].ends_with(&[' ']);
    let digit = |c: Option<&char>| c.is_some_and(char::is_ascii_digit);
    let t: String = c.iter().enumerate().map(|(k, x)| if matches!(x, 'x' | 'X') && !name(k) && digit(c[..k].iter().rfind(|c| **c != ' ')) && digit(c[k + 1..].iter().find(|c| **c != ' ')) { '*' } else { *x }).collect();
    t.trim().trim_end_matches(['.', '!', ';']).trim().to_string()
}
/// A number as people write it, with the way it was written. A comma may stand for a point or between thousands: both
/// readings come back, for one that is meant must not be marked wrong.
#[derive(Clone, Debug, PartialEq)]
pub struct Number {
    pub values: Vec<Rat>,
    pub way: Way,
    /// As it was typed.
    pub text: String,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Whole,
    Point,
    /// A fraction, whether it is in lowest terms, and whether it is mixed.
    Fraction { lowest: bool },
    Percent,
    /// a × 10^n and whether 1 ≤ a < 10
    Power { right: bool },
    /// Something that has to be worked out first.
    Sum,
}
fn digits(t: &str) -> bool {
    !t.is_empty() && t.len() < 40 && t.bytes().all(|b| b.is_ascii_digit())
}
fn point(t: &str) -> Option<Vec<Rat>> {
    let (sign, u) = match t.strip_prefix('-') { Some(u) => (-1, u.trim_start()), None => (1, t.strip_prefix('+').unwrap_or(t)) };
    let mut v = vec![];
    let plain = |u: &str| {
        let (a, b) = u.split_once('.').unwrap_or((u, ""));
        ((digits(a) || a.is_empty()) && (digits(b) || b.is_empty()) && !(a.is_empty() && b.is_empty())).then(|| Rat::parse(&format!("{}.{}", if a.is_empty() { "0" } else { a }, if b.is_empty() { "0" } else { b }))).flatten()
    };
    v.extend(plain(u));
    if u.contains(',') || u.contains(' ') || u.contains('\'') {
        // 1,234,567 and 1 234 567: groups of three behind the first
        let (a, b) = u.split_once('.').unwrap_or((u, ""));
        for s in [',', ' ', '\''] {
            let g: Vec<&str> = a.split(s).collect();
            if g.len() > 1 && g[0].len() < 4 && g[1..].iter().all(|g| g.len() == 3) && g.iter().all(|g| digits(g)) {
                v.extend(plain(&format!("{}.{b}", g.concat())));
            }
        }
        // 3,5 as a point, and 10.182,50 as in much of Europe
        if u.matches(',').count() == 1 && !u.contains('.') {
            v.extend(plain(&u.replace(',', ".")));
        }
    }
    // Two points stand between thousands, and so does one in front of a comma
    let (a, b) = u.split_once(',').unwrap_or((u, ""));
    let g: Vec<&str> = a.split('.').collect();
    if (g.len() > 2 || g.len() == 2 && u.contains(',')) && g[0].len() < 4 && g[1..].iter().all(|g| g.len() == 3) && g.iter().all(|g| digits(g)) {
        v.extend(plain(&format!("{}.{b}", g.concat())));
    }
    (!v.is_empty()).then(|| v.iter().map(|r| r * &Rat::from(sign)).collect())
}
fn number(t: &str) -> Option<Number> {
    let t = t.trim();
    let t = t.strip_prefix('(').and_then(|u| u.strip_suffix(')')).filter(|u| !u.contains(['(', ')'])).unwrap_or(t).trim();
    if let Some(u) = t.strip_suffix('%').or_else(|| t.strip_suffix("percent")).or_else(|| t.strip_suffix("per cent")) {
        let n = number(u)?;
        return matches!(n.way, Way::Whole | Way::Point | Way::Fraction { .. }).then(|| Number { values: n.values.iter().map(|r| r / &Rat::from(100)).collect(), way: Way::Percent, text: t.into() });
    }
    if let Some((n, k)) = large(t).and_then(|(u, k)| Some((number(u)?, k))) {
        return Some(Number { values: n.values.iter().map(|r| r * &Rat::from(k)).collect(), way: Way::Sum, text: t.into() });
    }
    if let Some(values) = point(t) {
        // 1,234 may be a whole number, and 5.0 is one as well
        let way = if values.iter().any(Rat::is_int) && !t.contains('.') { Way::Whole } else { Way::Point };
        return Some(Number { values, way, text: t.into() });
    }
    // 3.2*10^5 and 3.2e5
    let ten = |b: &'_ str| -> Option<usize> { b.trim_start().strip_prefix("10")?.trim_start().strip_prefix('^').map(|n| b.len() - n.len()) };
    let power = t.split_once('*').and_then(|(a, b)| ten(b).map(|k| (a, &b[k..])).or_else(|| ten(a).map(|k| (b, &a[k..])))).or_else(|| t.split_once(['e', 'E']));
    if let Some((a, n)) = power {
        let n = n.trim();
        let n: i64 = n.strip_prefix('(').and_then(|n| n.strip_suffix(')')).unwrap_or(n).trim().trim_start_matches('+').parse().ok().filter(|n: &i64| n.abs() < 400)?;
        let v = point(a.trim())?;
        let right = v.iter().any(|a| a.abs() >= Rat::one() && a.abs() < Rat::from(10));
        return Some(Number { values: v.iter().map(|a| a * &Rat::from(10).pow(n)).collect(), way: Way::Power { right }, text: t.into() });
    }
    let bare = |t| -> &str { let t: &str = t; t.trim().strip_prefix('(').and_then(|u| u.strip_suffix(')')).filter(|u| !u.contains(['(', ')'])).unwrap_or(t).trim() };
    let (mut sign, u) = match t.strip_prefix('-') { Some(u) => (-1, bare(u)), None => (1, t) };
    let (a, b) = u.split_once('/')?;
    let (mut a, mut b) = (bare(a), bare(b));
    // (-8)/3 and 8/-3 are -8/3
    for x in [&mut a, &mut b] {
        if let Some(u) = x.strip_prefix('-') { sign = -sign; *x = u.trim() }
    }
    let twice = t.matches('-').count() > 1;
    // Not 1/2/3
    let b: i64 = if digits(b) { b.parse().ok().filter(|b| *b > 0)? } else { return None };
    let (w, a) = match a.rsplit_once(" and ").or(a.rsplit_once([' ', '+'])) { Some((w, a)) => (w.trim().trim_end_matches('+').trim(), a.trim()), None => ("0", a) };
    if !digits(w) || !digits(a) {
        return None;
    }
    let (w, a): (i64, i64) = (w.parse().ok()?, a.parse().ok()?);
    let v = Rat::frac(a, b).try_add(&Rat::from(w))?;
    let lowest = *Rat::frac(a, b).den() == Int::from(b) && b > 1 && (w == 0 || a < b) && !twice;
    Some(Number { values: vec![&v * &Rat::from(sign)], way: Way::Fraction { lowest }, text: t.into() })
}
/// Words that stand around a number and say nothing against it: currencies and the like.
fn bare<'t>(t: &'t str, task: &str) -> &'t str {
    let mut t = t.trim();
    for w in ["the answer is ", "answer: ", "answer ", "it is ", "it's ", "= ", "="] {
        t = t.strip_prefix(w).unwrap_or(t).trim();
    }
    if task.contains('$') || task.contains("dollars") {
        t = t.strip_prefix('$').unwrap_or(t);
        for w in ["each", "dollars", "dollar", "bucks", "usd", "USD", "$"] {
            t = t.strip_suffix(w).unwrap_or(t).trim();
        }
    }
    if task.contains("percent") { t = t.strip_prefix("by ").unwrap_or(t).trim() }
    t
}
/// `x = 3`, `3`: what stands behind the letter.
fn behind<'t>(t: &'t str, x: &str) -> &'t str {
    let t = t.trim();
    let u = t.strip_prefix(x).or_else(|| t.strip_prefix(&x.to_uppercase())).map(str::trim_start).unwrap_or(t);
    // x1 = 2, x_2 = 3
    let u = if u.len() == t.len() { t.strip_suffix(x).and_then(|u| u.trim_end().strip_suffix('=')).map_or(t, str::trim) } else { u };
    let u = if u.len() < t.len() && t.starts_with(['x', 'X', 'y', 'Y', 'b']) { u.trim_start_matches(['_', '1', '2', '₁', '₂']).trim_start() } else { u };
    if u.len() < t.len() { u.strip_prefix(['=', ':', '∈']).unwrap_or(if u.starts_with("is ") { &u[3..] } else if t.starts_with(u) { u } else { t }).trim() } else { t }
}
/// The parts of "2 and 3", "x = 2 or x = 3", "{2, 3}", "2; 3", "2, 3".
fn parts(t: &str) -> Vec<String> {
    let t = t.trim();
    let t = [('{', '}'), ('(', ')'), ('[', ']')].iter().find_map(|(a, b)| t.strip_prefix(*a)?.strip_suffix(*b).filter(|u| !u.contains([*a, *b]))).unwrap_or(t);
    // x ∈ {2, 3}
    let t = t.strip_suffix('}').and_then(|u| u.split_once('{')).filter(|(a, _)| a.trim_end().ends_with(['=', '∈'])).map_or(t, |x| x.1);
    let mut t = format!("{t} ");
    for w in [" and ", " or ", " und ", " oder ", " with remainder ", " remainder ", " rem. ", " rem ", " rest ", " r ", " R ", " R. ", " & ", " v ", " / x", ";", "∨", "|"] {
        t = t.replace(w, if w.ends_with('x') { "\u{1}x" } else { "\u{1}" });
    }
    // x = 5 y = 2, x1 = 2 x2 = 4
    for x in [" x", " y"] {
        for k in ["", "1", "2", "_1", "_2", "₁", "₂"] {
            for e in [" =", "="] {
                t = t.replace(&format!("{x}{k}{e}"), &format!("\u{1}{}{k}=", x.trim()));
            }
        }
    }
    if !t.contains('\u{1}') || t.contains(", ") {
        t = t.replace(", ", "\u{1}");
    }
    if !t.contains('\u{1}') {
        t = t.replace(',', "\u{1}");
    }
    t.split('\u{1}').map(|p| p.trim().trim_end_matches(',').trim().to_string()).filter(|p| !p.is_empty()).collect()
}
/// Readable as a formula, and with nothing in it that the exercises do not have: a word is not a wrong answer.
fn formula(t: &str) -> Option<Expr> {
    let known = |n: &str| matches!(n, "x" | "y" | "n" | "a" | "b" | "m" | "C" | "K" | "c" | "k" | "Pi" | "E");
    let e = parse_math(t).ok()?;
    let fine = letters(&e).into_iter().all(known) && !e.any(&mut |p| p.as_str().is_some());
    fine.then_some(e).filter(|e| at(e, &|_| Some(0.7)).is_some() || at(e, &|_| Some(2.3)).is_some())
}
/// A number, or a formula without letters that is one: 3*4, sqrt(16), 2^3.
fn value(t: &str) -> Option<Number> {
    number(t).or_else(|| {
        let r = sum(&formula(t)?)?.as_number()?;
        Some(Number { values: vec![r], way: Way::Sum, text: t.into() })
    })
}
fn holds(n: &Number, r: &Rat) -> bool {
    n.values.iter().any(|v| v == r)
}

// ---------- the verdict ----------
pub fn judge(e: &Exercise, typed: &str) -> Verdict {
    let t = undress(&plain(typed));
    if t.is_empty() {
        return (Mark::Unclear, "Type an answer first.".into());
    }
    let low = t.to_lowercase();
    let t = bare(if low.starts_with(['a', 'i', 't']) { &low } else { &t }, &e.task);
    let v = match asked(e) { Some(asked) => measured(e, t, asked), None => chain(e, t) };
    v.unwrap_or_else(|| (Mark::Unclear, format!("I cannot read “{}” as an answer here. Write it like this: {}.", typed.trim(), example(&e.want))))
}
/// A length or an area, with a unit or without one.
fn measured(e: &Exercise, t: &str, asked: crate::dress::Unit) -> Option<Verdict> {
    let (t, unit) = unit(t);
    let Some(unit) = unit.filter(|u| *u != asked) else { return chain(e, t) };
    let shown = if asked.area { "cm²" } else { "cm" };
    if unit.area != asked.area {
        let v = chain(e, t)?;
        return if v.0 == Mark::Right { say(Mark::Unfinished, format!("The number is right, but {} is measured in {shown}.", if asked.area { "an area" } else { "a length" })) } else { Some(v) };
    }
    let v = chain(e, &format!("({}) * {}", t.rsplit('=').next()?.trim(), unit.factor))?;
    if matches!(v.0, Mark::Right | Mark::Unfinished) { say(Mark::Unfinished, format!("That is right in metres. Give it in {shown}.")) } else { say(Mark::Wrong, format!("Not right. I read this as {t} {}.", if unit.area { "m²" } else { "m" })) }
}
/// "4^2 - 9*4 = -20": the last side is the answer, and nothing in front of it may contradict it.
fn chain(e: &Exercise, t: &str) -> Option<Verdict> {
    let all = sides(e, t);
    let (last, before) = all.split_last()?;
    let v = one_side(e, last)?;
    let before: Vec<Verdict> = before.iter().filter_map(|s| one_side(e, s)).filter(|v| v.0 != Mark::Unclear).collect();
    let good = |v: &Verdict| matches!(v.0, Mark::Right | Mark::Unfinished);
    if good(&v) && !before.iter().all(good) {
        return say(Mark::Unclear, format!("The two sides of this are not equal: {}. Type the answer alone.", all.join(" = ")));
    }
    // (x + 6)(x + 8) = x^2 + 14x + 48 has the answer in front; 3*4 = 12 has it behind
    let first = before.into_iter().find(|b| b.0 == Mark::Right).filter(|_| v.0 == Mark::Unfinished);
    Some(first.unwrap_or(v))
}
fn one_side(e: &Exercise, t: &str) -> Option<Verdict> {
    match &e.want {
        Want::Number(r, form) => a_number(e, t, r, *form),
        Want::InOrder(v) => in_order(e, t, v),
        Want::Ratio(v) => a_ratio(t, v),
        Want::Roots(v) => roots(t, v),
        Want::Point(x, y) => a_point(t, x, y),
        Want::Same(shape) => an_expression(e, t, *shape),
        Want::UpToConstant => an_integral(e, t),
        Want::Side { below, with, end } => a_side(t, *below, *with, end),
        Want::Primes(n) => some_primes(t, *n),
    }
}
/// An answer of this sort, to show how one is typed. Never the answer itself.
fn example(w: &Want) -> &'static str {
    match w {
        Want::Number(_, Form::Lowest) => "3/4, or 1 3/4",
        Want::Number(_, Form::Percent) => "35%",
        Want::Number(_, Form::Standard) => "3.2*10^5",
        Want::Number(..) => "12, or 3/4, or 0.75",
        Want::InOrder(_) => "12 and 3",
        Want::Ratio(_) => "3:4",
        Want::Roots(v) if v.len() == 1 => "x = 7",
        Want::Roots(_) => "x = 7 or x = -1",
        Want::Point(..) => "x = 7 and y = -1",
        Want::Same(Shape::Root) => "7sqrt(5)",
        Want::Same(Shape::Factored) => "(x + 7)(x - 1)",
        Want::Same(Shape::Square) => "(x + 7)^2 - 1",
        Want::Same(Shape::OnePower) => "x^7",
        Want::Same(_) => "7x - 1, with * for times and ^ for powers",
        Want::UpToConstant => "7x^2 + C",
        Want::Side { .. } => "x > 7",
        Want::Primes(_) => "2^2 * 7",
    }
}
/// What was read, for an answer that is not right: the person sees whether it was read as meant.
fn read_as(n: &Number) -> String {
    match &n.values[..] { [_] => n.text.replace('*', " × "), v => v.iter().map(|r| short(r.to_f64())).collect::<Vec<_>>().join(" or ") }
}
fn a_number(e: &Exercise, t: &str, r: &Rat, form: Form) -> Option<Verdict> {
    let t = ["x", "b", "y"].iter().map(|x| behind(t, x)).find(|u| u.len() < t.len()).unwrap_or(t);
    // 56 r 0
    let t = parts_of_division(t).filter(|(_, r)| *r == "0").map_or(t, |x| x.0);
    let n = value(t)?;
    // "What percentage" may be answered with the bare number
    let hundred = r * &Rat::from(100);
    if form == Form::Percent {
        return match (holds(&n, r), holds(&n, &hundred), n.way) {
            (true, _, Way::Percent) => say(Mark::Right, "Right."),
            (_, true, Way::Whole | Way::Point) => say(Mark::Right, "Right. The sign % belongs to it."),
            (true, ..) => say(Mark::Unfinished, "The value is right. Write it as a percentage."),
            _ if e.task.contains("falls") && (holds(&n, &-r) || holds(&n, &-&hundred)) => say(Mark::Right, "Right. The word \"falls\" says already that it becomes less, so the sign - is not needed."),
            _ => say(Mark::Wrong, format!("Not right. I read this as {}.", read_as(&n))),
        };
    }
    if holds(&n, r) {
        let told = match (form, n.way) {
            (Form::Any, Way::Sum) => "The value is right. Work it out to one number.",
            (Form::Any, _) => "",
            (Form::Lowest, Way::Whole) => "",
            (Form::Lowest, Way::Fraction { lowest: true }) => "",
            (Form::Lowest, Way::Fraction { .. }) => "The value is right. The fraction can still be simplified.",
            // "Work out" asks for no form, and an exact decimal is one
            (Form::Lowest, Way::Point) if e.task.is_empty() => "",
            (Form::Lowest, _) => "The value is right. Write it as a fraction in lowest terms.",
            (Form::Decimal, Way::Point | Way::Whole) => "",
            (Form::Decimal, _) if e.task.contains("ordinary") => "The value is right. Write it out as an ordinary number.",
            (Form::Decimal, _) => "The value is right. Write it as a decimal number.",
            (Form::Standard, Way::Power { right: true }) => "",
            (Form::Standard, Way::Power { .. }) => "The value is right. The number in front has to be at least 1 and less than 10.",
            (Form::Standard, _) => "The value is right. Write it in standard form, like 3.2 × 10^5.",
            (Form::Percent, _) => "",
        };
        return if told.is_empty() { say(Mark::Right, "Right.") } else { say(Mark::Unfinished, told) };
    }
    if form != Form::Decimal && !e.task.starts_with("Round") && rounded(&n, t, r) {
        return say(Mark::Unfinished, "That is close, but rounded. Give the exact value.");
    }
    // 10.182 for 10182
    if n.way == Way::Point && t.split_once('.').is_some_and(|(_, b)| b.len() == 3) && holds(&n, &(r / &Rat::from(1000))) {
        return say(Mark::Unclear, format!("I read the point in {} as a decimal point. If it stands between thousands, leave it out.", n.text));
    }
    say(Mark::Wrong, format!("Not right. I read this as {}.{}", read_as(&n), if holds(&n, &-r) { " Look at the sign." } else { "" }))
}

/// The value rounded to the places that were typed: 0.33 for 1/3.
fn rounded(n: &Number, t: &str, r: &Rat) -> bool {
    let places = t.split(['.', ',']).nth(1).map_or(0, |d| d.chars().take_while(char::is_ascii_digit).count()) as i64;
    n.way == Way::Point && places > 0 && n.values.iter().any(|v| &(v - r).abs() * &Rat::from(2) <= Rat::from(10).pow(-places))
}
/// `12r3`, `12 rem 3` and `12 (3)`: the quotient and what is left.
fn parts_of_division(t: &str) -> Option<(&str, &str)> {
    let (a, b) = t.strip_suffix(')').and_then(|u| u.split_once(" (")).or_else(|| t.split_once(['r', 'R']))?;
    let b = ["emainder", "emaining", "est", "em.", "em", "."].iter().find_map(|w| b.strip_prefix(w)).unwrap_or(b);
    let (a, b) = (a.trim().trim_end_matches("with").trim().trim_end_matches(','), b.trim());
    (digits(a) && digits(b)).then_some((a, b))
}
/// The numbers behind another in the order that was asked for.
fn in_order(e: &Exercise, t: &str, v: &[Rat]) -> Option<Verdict> {
    let division = e.on.split_once(" ÷ ");
    let list = match (parts_of_division(t), division) {
        (Some((a, b)), _) => vec![a.to_string(), b.to_string()],
        // 40:64 and 30 135 135 are shares
        (None, None) if t.contains(':') || t.contains('/') && !t.contains(' ') => t.split([':', '/']).map(String::from).collect(),
        (None, None) if t.split(' ').count() == v.len() && t.split(' ').all(digits) => t.split(' ').map(String::from).collect(),
        _ => parts(t),
    };
    let p: Vec<Number> = list.iter().map(|p| value(result(p).trim_start_matches('$'))).collect::<Option<_>>()?;
    let read = p.iter().map(read_as).collect::<Vec<_>>().join(" and ");
    // 49 4/11 for 543 ÷ 11
    if let (Some((a, b)), [n]) = (division.and_then(|(a, b)| Some((Rat::parse(a)?, Rat::parse(b)?))), &p[..]) {
        if holds(n, &(&a / &b)) {
            return say(Mark::Unfinished, "The value is right. Give the whole number and the remainder.");
        }
    }
    if p.len() != v.len() {
        return say(Mark::Partly, format!("{} numbers are asked for, and I read {read}.", ["No", "One", "Two", "Three"][v.len().min(3)]));
    }
    if p.iter().zip(v).all(|(p, v)| holds(p, v)) {
        return say(Mark::Right, "Right.");
    }
    // Each of them as often as it is there
    let mut left: Vec<&Number> = p.iter().collect();
    if v.iter().all(|v| left.iter().position(|p| holds(p, v)).map(|k| left.remove(k)).is_some()) {
        return say(Mark::Partly, "These are the numbers, but in another order.");
    }
    say(Mark::Wrong, format!("Not right. I read this as {read}."))
}
fn a_ratio(t: &str, v: &[Rat]) -> Option<Verdict> {
    let t = t.replace(" to ", ":");
    let p: Vec<Number> = t.split(if t.contains(':') { ':' } else { '/' }).map(value).collect::<Option<_>>()?;
    let p: Vec<&Rat> = p.iter().map(|n| &n.values[0]).collect();
    if p.len() != v.len() {
        return None;
    }
    if p.iter().zip(v).all(|(p, v)| *p == v) {
        return say(Mark::Right, "Right.");
    }
    let read = p.iter().map(|r| r.to_string()).collect::<Vec<_>>().join(":");
    // a : b = c : d where a d = b c
    if !p[0].is_zero() && p.iter().zip(v).all(|(q, u)| *q * &v[0] == u * p[0]) {
        return say(Mark::Unfinished, "It is the same ratio, but it can still be simplified.");
    }
    say(Mark::Wrong, format!("Not right. I read this as {read}."))
}
fn roots(t: &str, v: &[Rat]) -> Option<Verdict> {
    let t = t.replace("+/-", "±").replace("+-", "±");
    // 3 ± 1
    if let Some((a, b)) = t.split_once('±').filter(|(a, _)| !behind(a, "x").trim().is_empty()) {
        let a = behind(a, "x").trim();
        return roots(&format!("{a} + ({b}); {a} - ({b})"), v);
    }
    // "2 4" and "2/4" may be two solutions, and only the first can be nothing else
    if let ([_, _], Some((a, b))) = (v, t.split_once([' ', '/']).filter(|(a, b)| number(a).is_some() && number(b).is_some())) {
        if v.iter().all(|v| [a, b].iter().any(|t| number(t).is_some_and(|n| holds(&n, v)))) {
            return if t.contains('/') { say(Mark::Unclear, format!("Is this one fraction or two solutions? Write {a} and {b} if you mean two.")) } else { say(Mark::Right, "Right.") };
        }
    }
    // One number with a comma in it, where one is asked for
    let single = if v.len() == 1 { value(behind(&t, "x")).map(|n| vec![(n, t.clone())]) } else { None };
    let p = match single {
        Some(p) => p,
        None => {
            let mut p = vec![];
            for t in parts(&t) {
                let u = behind(&t, "x");
                match u.strip_prefix('±') {
                    Some(u) => p.extend([(value(u)?, u.to_string()), (value(&format!("-{}", u.trim()))?, u.to_string())]),
                    None => p.push((value(u)?, u.to_string())),
                }
            }
            p
        }
    };
    if p.is_empty() {
        return None;
    }
    let bad: Vec<_> = p.iter().filter(|(n, _)| !v.iter().any(|v| holds(n, v))).collect();
    let found = v.iter().filter(|v| p.iter().any(|(n, _)| holds(n, v))).count();
    let is = |b: &[&(Number, String)]| b.iter().map(|(n, _)| read_as(n)).collect::<Vec<_>>().join(" and ");
    if let [first, ..] = bad[..] {
        if v.iter().any(|r| rounded(&first.0, &first.1, r)) {
            return say(Mark::Unfinished, format!("{} is close, but rounded. Give the exact value.", read_as(&first.0)));
        }
        return match found {
            0 => say(Mark::Wrong, format!("Not right: with x = {} the two sides are not equal.", is(&bad))),
            _ => say(Mark::Partly, format!("A part of it is right, but with x = {} the two sides are not equal.", is(&bad))),
        };
    }
    if found < v.len() {
        return say(Mark::Partly, format!("x = {} is right, and there is another solution.", read_as(&p[0].0)));
    }
    say(Mark::Right, "Right.")
}
fn a_point(t: &str, x: &Rat, y: &Rat) -> Option<Verdict> {
    // (x, y) = (5, 2)
    let t = t.split_once('=').filter(|(a, _)| a.replace(' ', "") == "(x,y)").map_or(t, |x| x.1.trim());
    let p = parts(t);
    let named = |n: &str| p.iter().find(|p| behind(p, n).len() < p.len()).map(|p| behind(p, n));
    let (a, b) = match (named("x"), named("y"), &p[..]) {
        (None, None, [a, b]) => (Some(&a[..]), Some(&b[..])),
        (None, None, _) => return None,
        (a, b, _) => (a, b),
    };
    let of = |t: Option<&str>| match t { Some(t) => value(t).map(Some), None => Some(None) };
    let (a, b) = (of(a)?, of(b)?);
    let right = |n: &Option<Number>, r: &Rat| n.as_ref().map(|n| holds(n, r));
    let read = [("x", &a), ("y", &b)].iter().filter_map(|(l, n)| Some(format!("{l} = {}", read_as(n.as_ref()?)))).collect::<Vec<_>>().join(" and ");
    match (right(&a, x), right(&b, y)) {
        (Some(true), Some(true)) => say(Mark::Right, "Right."),
        (Some(true), None) => say(Mark::Partly, "x is right, and y is missing."),
        (None, Some(true)) => say(Mark::Partly, "y is right, and x is missing."),
        (Some(true), _) => say(Mark::Partly, format!("x is right and y is not. I read {read}.")),
        (_, Some(true)) => say(Mark::Partly, format!("y is right and x is not. I read {read}.")),
        _ => say(Mark::Wrong, format!("Not right. I read this as {read}.")),
    }
}
/// What stands behind the last sign of equality: `y' = 2x`, `sqrt(8) = 2sqrt(2)`.
fn result(t: &str) -> &str {
    t.rsplit('=').next().unwrap_or(t).trim()
}
/// A formula in the way of a schoolbook, for a sentence.
fn written(e: &Expr) -> String {
    [("Sin[", "sin("), ("Cos[", "cos("), ("Tan[", "tan("), ("Log[", "ln("), ("Sqrt[", "√("), ("Exp[", "exp("), ("Abs[", "abs("), ("Pi", "π"), ("E^", "e^"), ("]", ")"), ("*", " ")].iter().fold(quod_expr::plain(e), |t, (a, b)| t.replace(a, b))
}
fn differs(typed: &Expr, s: Same) -> Option<Verdict> {
    let read = written(typed);
    match s {
        Same::No(_, a, b) if letters(typed).is_empty() => say(Mark::Wrong, format!("Not right. I read this as {read}, about {}{}.", short(a), if (a + b).abs() < 1e-9 { ". Look at the sign" } else { "" })),
        Same::No(place, a, b) => say(Mark::Wrong, format!("Not right. I read this as {read}. With {place} that gives {}, and the right answer gives {}.", short(a), short(b))),
        _ => say(Mark::Unclear, format!("I read this as {read}, and I cannot tell whether it is the same as my answer.")),
    }
}
/// What people call the constant of an integral.
const CONSTANTS: [&str; 4] = ["C", "c", "k", "K"];
/// A letter that the exercise does not have.
fn stranger(e: &Exercise, typed: &Expr, constants: &[&str]) -> Option<Verdict> {
    let of = |t: &str| parse_math(t).ok().map(|e| letters(&e)).unwrap_or_default();
    let own = [of(result(&e.answer)), of(&e.on.replace(['×', '÷'], "*"))].concat();
    let n = letters(typed).into_iter().find(|n| !own.contains(n) && !constants.contains(n))?;
    say(Mark::Unclear, format!("There is no {n} in this exercise."))
}
fn an_expression(e: &Exercise, t: &str, shape: Shape) -> Option<Verdict> {
    let answer = parse_math(result(&e.answer)).ok()?;
    // The equation of a line may be typed in any form
    if let Some((a, b)) = t.split_once('=').filter(|(a, b)| e.answer.starts_with("y =") && (a.contains('y') || b.contains('y'))) {
        let d = sum(&formula(a)?)?.add(&sum(&formula(b)?)?, &Rat::from(-1))?;
        let y: Product = (1, BTreeMap::from([("y".to_string(), 1)]));
        let k = d.0.get(&y).cloned().unwrap_or_else(Rat::zero);
        let own = Sum::atom("y".into(), 1).add(&sum(&answer)?, &Rat::from(-1))?;
        return if !k.is_zero() && Sum::default().add(&own, &k)? == d { say(Mark::Right, "Right.") } else { say(Mark::Wrong, "Not right: this line does not go through both points.") };
    }
    let t = &t.replace('[', "(").replace(']', ")");
    let typed = formula(result(t))?;
    if let Some(n) = number(t).filter(|n| at(&answer, &|_| None).and_then(Rat::from_f64).is_some_and(|r| rounded(n, t, &r))) {
        return say(Mark::Unfinished, format!("{} is close, but rounded. Give the exact value.", n.text));
    }
    if let Some(v) = stranger(e, &typed, &[]) {
        return Some(v);
    }
    match same(&typed, &answer, false) {
        Same::Yes => {}
        s => return differs(&typed, s),
    }
    let told = match shape {
        Shape::Any => None,
        Shape::Expanded => (!collected(&typed)).then_some("Now multiply out and collect what is alike."),
        Shape::Factored => factored(&typed),
        Shape::Square => (!squared(&typed)).then_some("Write it as a square with a number added, like (x + 7)^2 - 1."),
        Shape::OnePower => (!one_power(&typed)).then_some("Write it with one power only."),
        Shape::Root => rooted(&typed),
    };
    // √208 is as exact as 4√13
    if told.is_some() && shape == Shape::Root && e.task.contains("exactly") {
        return say(Mark::Right, "Right. The root can still be simplified.");
    }
    match told { None => say(Mark::Right, "Right."), Some(t) => say(Mark::Unfinished, format!("The value is right. {t}")) }
}
fn an_integral(e: &Exercise, t: &str) -> Option<Verdict> {
    let answer = parse_math(&e.answer).ok()?;
    // Any letter may stand for the constant
    let t = t.replace('[', "(").replace(']', ")");
    let t = t.strip_suffix("+ D").or(t.strip_suffix("+D")).map_or(t.clone(), |t| format!("{t} + C"));
    let typed = formula(result(&t))?;
    if let Some(v) = stranger(e, &typed, &CONSTANTS) {
        return Some(v);
    }
    let constant = |e: &Expr| e.any(&mut |x| CONSTANTS.iter().any(|n| x.is_sym(n)));
    let split = |e: &Expr| {
        let (with, without): (Vec<Expr>, Vec<Expr>) = terms(e).into_iter().map(|(neg, t)| if neg { Expr::call("Times", vec![Expr::from(-1), t]) } else { t }).partition(|t| constant(t));
        // C stands alone: C x is no constant
        let alone = with.iter().all(|t| letters(t).iter().all(|n| CONSTANTS.contains(n)));
        (Expr::call("Plus", without), with.len(), alone)
    };
    let ((typed_f, with, alone), (own, ..)) = (split(&typed), split(&answer));
    if !alone {
        return say(Mark::Wrong, "Not right: the constant has to be added as a number of its own, + C.");
    }
    match same(&typed_f, &own, true) {
        Same::Yes if with > 0 => say(Mark::Right, "Right."),
        Same::Yes => say(Mark::Unfinished, "Right up to the constant: every antiderivative has a + C at its end."),
        Same::No(..) => say(Mark::Wrong, format!("Not right: the derivative of {} is something else.", written(&typed_f))),
        Same::Open => differs(&typed, Same::Open),
    }
}
fn a_side(t: &str, below: bool, with: bool, end: &Rat) -> Option<Verdict> {
    // {x | x >= 9}, x in [9, oo) and ]-5, oo[
    let t = t.strip_prefix('{').and_then(|t| t.strip_suffix('}')).and_then(|t| t.split_once(['|', ':'])).map_or(t, |x| x.1.trim());
    let t = ["x ∈", "x in "].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(t).trim();
    let t = &if t.contains(['∞', 'o', 'f']) { t.strip_prefix(']').map_or(t.to_string(), |t| format!("({t}")) } else { t.to_string() };
    let t = &t.strip_suffix('[').map_or(t.to_string(), |t| format!("{t})"));
    let (v, less, equal) = if let Some(u) = t.strip_prefix(['(', '[']).and_then(|u| u.strip_suffix([')', ']'])) {
        // (3, oo) and [3, ∞)
        let (a, b) = u.split_once(';').or(u.rsplit_once(','))?;
        let far = |s: &str| matches!(s.trim().trim_start_matches(['+', '-']).trim().to_lowercase().as_str(), "∞" | "oo" | "inf" | "infinity");
        match (far(a), far(b)) {
            (true, false) if a.trim().starts_with('-') => (value(b)?, true, t.ends_with(']')),
            (false, true) if !b.trim().starts_with('-') => (value(a)?, false, t.starts_with('[')),
            _ => return None,
        }
    } else {
        let k = t.find(['<', '>', '≤', '≥'])?;
        let sign = t[k..].chars().next()?;
        let (a, b) = (t[..k].trim(), t[k + sign.len_utf8()..].trim());
        let (v, turned) = if a.eq_ignore_ascii_case("x") { (b, false) } else if b.eq_ignore_ascii_case("x") { (a, true) } else { return None };
        (value(v)?, matches!(sign, '<' | '≤') != turned, matches!(sign, '≤' | '≥'))
    };
    let read = format!("x {}{} {}", if less { '<' } else { '>' }, if equal { "=" } else { "" }, read_as(&v));
    match (holds(&v, end), less == below, equal == with) {
        (true, true, true) => say(Mark::Right, "Right."),
        (true, true, false) => say(Mark::Partly, if with { "Almost: the number itself is a solution as well." } else { "Almost: the number itself is no solution." }),
        (true, false, _) => say(Mark::Partly, format!("The number is right. Look at the direction of the sign. I read {read}.")),
        _ => say(Mark::Wrong, format!("Not right. I read this as {read}.")),
    }
}
fn some_primes(t: &str, n: u64) -> Option<Verdict> {
    let (mut all, mut other) = (1u64, None);
    let t = result(t).replace(" and ", " ").replace([',', ';', '*'], " ").replace(" ^", "^").replace("^ ", "^");
    for p in t.split_whitespace() {
        let (b, k) = p.split_once('^').unwrap_or((p, "1"));
        let (b, k): (u64, u32) = (b.trim().parse().ok()?, k.trim().trim_matches(['(', ')']).parse().ok()?);
        all = all.checked_mul(b.checked_pow(k)?).filter(|v| *v < 1 << 50)?;
        // 1 is no prime number either
        if b < 2 || (2..b).take_while(|q| q * q <= b).any(|q| b % q == 0) {
            other = Some(b);
        }
    }
    match other {
        _ if all != n => say(Mark::Wrong, format!("Not right: that product is {all}, not {n}.")),
        Some(b) => say(Mark::Unfinished, format!("The product is right, but {b} is not a prime number.")),
        None => say(Mark::Right, "Right."),
    }
}

// ---------- the form, on what was typed ----------
/// The terms of a sum, each with whether it is taken away.
fn terms(e: &Expr) -> Vec<(bool, Expr)> {
    let turned = |v: Vec<(bool, Expr)>| v.into_iter().map(|(n, t)| (!n, t)).collect::<Vec<_>>();
    match (e.head_name(), e.args()) {
        (Some("Plus"), a) => a.iter().flat_map(terms).collect(),
        (Some("Minus"), [a]) => turned(terms(a)),
        (Some("Subtract"), [a, b]) => [terms(a), turned(terms(b))].concat(),
        // -(3 x) as the parser writes it
        (Some("Times"), [m, a]) if m.is_int(-1) => turned(terms(a)),
        _ => vec![(false, e.clone())],
    }
}
/// The factors of a product with their exponents; what stands below the line has negative ones.
fn factors(e: &Expr) -> Vec<(Expr, i64)> {
    let turned = |v: Vec<(Expr, i64)>| v.into_iter().map(|(b, k)| (b, -k)).collect::<Vec<_>>();
    match (e.head_name(), e.args()) {
        (Some("Times"), a) => a.iter().flat_map(factors).collect(),
        (Some("Minus"), [a]) => factors(a),
        (Some("Divide"), [a, b]) => [factors(a), turned(factors(b))].concat(),
        (Some("Power"), [b, k]) => match k.as_i64() { Some(k) => vec![(b.clone(), k)], None => vec![(e.clone(), 1)] },
        _ => vec![(e.clone(), 1)],
    }
}
fn is_number(e: &Expr) -> bool {
    e.as_rat().is_some()
}
/// A number once, or a fraction in lowest terms, as `3` or `3/4` in front of the rest.
fn one_number(f: &[(Expr, i64)]) -> bool {
    let n: Vec<_> = f.iter().filter(|(b, _)| is_number(b) && !b.is_int(1) && !b.is_int(-1)).collect();
    match n[..] {
        [] => true,
        [(_, k)] => k.abs() == 1,
        [(a, 1), (b, -1)] | [(b, -1), (a, 1)] => matches!((a.as_int(), b.as_int()), (Some(a), Some(b)) if a.gcd(b).is_one()),
        _ => false,
    }
}
/// A sum of products, each with one number and no letter twice, and no two alike.
fn collected(e: &Expr) -> bool {
    let t = terms(e);
    t.iter().all(|(_, t)| {
        let f = factors(t);
        let mut l: Vec<_> = f.iter().filter_map(|(b, _)| b.as_sym()).map(|s| s.name()).collect();
        let n = l.len();
        l.sort();
        l.dedup();
        l.len() == n && f.iter().all(|(b, _)| is_number(b) || b.as_sym().is_some()) && one_number(&f)
    }) && sum(e).is_some_and(|s| s.0.len() == t.len())
}
fn factored(e: &Expr) -> Option<&'static str> {
    let t = terms(e);
    let [(_, e)] = &t[..] else { return Some("Now write it as a product.") };
    for (b, _) in factors(e) {
        if is_number(&b) || b.as_sym().is_some() {
            continue;
        }
        let c = sum(&b).and_then(|s| s.coefficients("x"));
        let Some(c) = c else { return Some("Now write it as a product of brackets that cannot be split any further.") };
        let c: Vec<&Rat> = c.iter().filter(|r| !r.is_zero()).collect();
        if c.iter().all(|r| r.is_int()) && !c.iter().fold(Int::from(0), |g, r| g.gcd(r.num())).is_one() {
            return Some("The terms in a bracket still have a common factor.");
        }
        if sum(&b).and_then(|s| s.degree("x")).is_some_and(|d| d > 1) {
            return Some("A bracket can still be split.");
        }
    }
    None
}
/// a (x + p)^2 + q
fn squared(e: &Expr) -> bool {
    let t = terms(e);
    let square = |t: &Expr| {
        let f = factors(t);
        one_number(&f) && f.iter().filter(|(b, _)| !is_number(b)).all(|(b, k)| *k == 2 && sum(b).and_then(|s| s.degree("x")) == Some(1)) && f.iter().filter(|(b, _)| !is_number(b)).count() == 1
    };
    t.iter().filter(|(_, t)| square(t)).count() == 1 && t.iter().filter(|(_, t)| sum(t).and_then(|s| s.as_number()).is_some()).count() == t.len() - 1 && t.len() < 3
}
fn one_power(e: &Expr) -> bool {
    let f = factors(e);
    one_number(&f) && f.iter().filter(|(b, _)| !is_number(b)).count() == 1 && f.iter().all(|(b, _)| is_number(b) || b.as_sym().is_some())
}
fn rooted(e: &Expr) -> Option<&'static str> {
    let t = terms(e);
    for (_, t) in &t {
        let f = factors(t);
        let under = |b: &Expr| match (b.head_name(), b.args()) { (Some("Sqrt"), [n]) => Some(n.clone()), (Some("Power"), [n, h]) if sum(h).and_then(|h| h.as_number()) == Some(Rat::frac(1, 2)) => Some(n.clone()), _ => None };
        let r: Vec<_> = f.iter().filter_map(|(b, k)| Some((under(b)?, *k))).collect();
        if r.iter().any(|(_, k)| *k < 0) {
            return Some("Now take the root out of the denominator.");
        }
        if r.iter().any(|(n, _)| !n.as_int().and_then(|n| n.to_u64()).is_some_and(|n| n > 1 && squares(n).0 == 1)) {
            return Some("A square number can still be taken out of the root.");
        }
        if r.len() > 1 || r.iter().any(|(_, k)| *k != 1) || !one_number(&f) || f.iter().any(|(b, _)| !is_number(b) && under(b).is_none()) {
            return Some("It can still be written with one number and one root.");
        }
    }
    (sum(e).map(|s| s.0.len()) != Some(t.len()) && e.as_rat() != Some(Rat::zero())).then_some("Now add up what is alike.")
}
/// `x^2 - 5x + 6` from the numbers and what they stand before.
pub fn poly_text(t: &[(i64, &str)]) -> String {
    let mut out = String::new();
    for (c, x) in t.iter().filter(|t| t.0 != 0) {
        let sign = match (out.is_empty(), *c < 0) { (true, true) => "-", (true, false) => "", (_, true) => " - ", _ => " + " };
        let n = if c.abs() == 1 && !x.is_empty() { String::new() } else { c.abs().to_string() };
        out += &format!("{sign}{n}{x}");
    }
    if out.is_empty() { "0".into() } else { out }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::make::{series, topic};
    fn mark(name: &str, level: usize, number: usize, typed: &str) -> Mark {
        judge(&series(topic(name).unwrap(), level, 1, number)[number - 1], typed).0
    }
    /// Ways of people to write the same thing, collected by hand.
    #[test]
    fn right_work_is_right_in_every_dress() {
        for (t, l, n, all) in [
            ("quadratic equations", 0, 1, "x = 2 or x = 4|4, 2|{2, 4}|x=2 v x=4|x1 = 2, x2 = 4|x1=2 x2=4|2 and 4|2 4|x ∈ {2, 4}|x = 8/2; x = 2|2,4|x = 3 ± 1|3+-1|x = 2 / x = 4"),
            ("simultaneous equations", 0, 1, "(5, 2)|(x,y) = (5,2)|x = 5 y = 2|y=2, x=5|5,2|x is 5 and y is 2"),
            ("linear equations", 0, 1, "9|x=9.|X = 9|9 = x|9.0|x -> 9|x == 9|x equals 9"),
            ("fractions", 0, 2, "14/11|1 3/11|14 / 11|1+3/11|1 and 3/11|2/11 + 12/11 = 14/11"),
            ("integrals", 0, 1, "3x^4-x^2+4x+C|3x^4-x^2+4x+const|3x^4-x^2+4x+D|c + 4x - x² + 3x⁴|x(3x^3-x+4)+K"),
            ("derivatives", 1, 1, "-6 sin 2x|-6sin(2x)|−6·sin(2·x)|-12 sin x cos x|f'(x) = -6sin(2x)"),
            ("slopes and lines", 1, 1, "y = 7x + 2|7x+2|7x - y + 2 = 0|y - 7x = 2"),
            ("standard form", 0, 1, "4.2 × 10⁶|4200000 = 4.2*10^6|10^6 * 4.2|4.2e+6|4.2*10^6|4.2x10^6|4,2e6"),
            ("inequalities", 0, 1, "x >= 9|9 ≤ x|[9, ∞)|x ≥ 9.0|x ∈ [9; ∞[|{x : x >= 9}|x is at least 9|x is greater than or equal to 9"),
            ("prime factors", 0, 4, "2*3*5|5x3x2|2, 3, 5|2 3 5|30 = 2 * 3 * 5"),
            ("area and perimeter", 2, 1, "28π|28 pi cm|2*14*pi|C = 28π"),
            ("percentages", 2, 1, "600|$600|600 dollars|600.00|600 USD"),
            ("division", 2, 1, "49 r 4|49r4|49 remainder 4|49, 4|49 rem. 4|49 R. 4|49 with remainder 4|q = 49, r = 4|49 (4)"),
            ("division", 1, 1, "56|56 r 0|56 remainder 0|224/4 = 56"),
            ("negative numbers", 1, 1, "-7|minus 7|negative 7"),
            ("rounding", 0, 1, "6900|≈ 6900|about 6900|6.900,0"),
            ("fractions", 2, 1, "41/10|4 1/10|4.1|4 and 1/10"),
            ("multiplying fractions", 2, 3, "3¾|3.75|15⁄4"),
            ("fractions, decimals and percentages", 1, 1, "12½%|12.5 percent|12.5 pct"),
            ("ratios", 0, 1, "1:6|9:54 = 1:6"),
            ("ratios", 1, 3, "40 and 64|40:64|40/64|$40 and $64"),
            ("ratios", 2, 2, "30, 135 and 135|30 135 135|30:135:135"),
            ("standard form", 1, 2, "9.76*10^-1|9.76 x 10^(-1)"),
            ("expanding brackets", 1, 1, "x^2+9x+8|x^2 + 9x + 8 = (x+1)(x+8)|(X+1)(X+8) = X^2+9X+8"),
            ("factoring", 0, 1, "(x+6)(x+8)|[x+6][x+8]|(x+6)(x+8) = x^2+14x+48"),
            ("inequalities", 1, 1, "x > -5|]-5, ∞[|x > −5"),
            ("slopes and lines", 0, 1, "-8/3|-(8/3)|8/-3|(-8)/3|m = -8/3"),
            ("Pythagoras", 0, 1, "104|c = 104 cm|sqrt(40^2+96^2) = 104"),
            ("Pythagoras", 2, 1, "4√13|√208|c = 4√13 cm"),
            ("area and perimeter", 1, 1, "112|112cm2|112 square cm|A = 112 cm²"),
            ("sequences", 1, 1, "a_55 = -161|1-54*3 = -161"),
        ] {
            for typed in all.split('|') {
                assert_eq!(mark(t, l, n, typed), Mark::Right, "{t}: {typed}");
            }
        }
    }
    #[test]
    fn value_and_form_are_two_questions() {
        for (t, l, n, typed, m) in [
            ("simplifying fractions", 0, 1, "2/4", Mark::Unfinished),
            ("simplifying fractions", 0, 1, "0.5", Mark::Unfinished),
            ("fractions", 1, 1, "0.3667", Mark::Unfinished),
            ("fractions", 1, 1, "0.3", Mark::Wrong),
            ("quadratic equations", 0, 1, "2", Mark::Partly),
            ("quadratic equations", 0, 1, "2 and 5", Mark::Partly),
            ("quadratic equations", 0, 1, "banana", Mark::Unclear),
            ("factoring", 0, 1, "x^2 + 14x + 48", Mark::Unfinished),
            ("completing the square", 2, 1, "3((x-1)^2-3)", Mark::Unfinished),
            ("roots", 0, 1, "2√24", Mark::Unfinished),
            ("roots", 0, 1, "9.798", Mark::Unfinished),
            ("powers", 0, 1, "x^10", Mark::Unclear),
            ("integrals", 0, 1, "3x^4-x^2+4x", Mark::Unfinished),
            ("integrals", 0, 1, "3x^4-x^2+Cx+4x", Mark::Wrong),
            ("derivatives", 1, 1, "6sin(2x)", Mark::Wrong),
            ("inequalities", 0, 1, "x > 9", Mark::Partly),
            ("times tables", 0, 1, "10^10^10^10", Mark::Unclear),
            ("times tables", 0, 1, "", Mark::Unclear),
            // Right numbers with the wrong unit, or in another one
            ("area and perimeter", 1, 1, "112 cm", Mark::Unfinished),
            ("area and perimeter", 1, 1, "0.0112 m²", Mark::Unfinished),
            ("Pythagoras", 0, 1, "104 cm²", Mark::Unfinished),
            ("Pythagoras", 0, 1, "1.04 m", Mark::Unfinished),
            ("Pythagoras", 0, 1, "104 m", Mark::Wrong),
            // What may be meant in two ways is not called wrong
            ("addition", 2, 1, "10.182", Mark::Unclear),
            ("quadratic equations", 0, 1, "2/4", Mark::Unclear),
            // One share twice is not the three shares in another order
            ("ratios", 2, 2, "30, 135, 134", Mark::Wrong),
            ("ratios", 2, 2, "135, 30, 135", Mark::Partly),
            ("division", 2, 1, "49 4/11", Mark::Unfinished),
            ("times tables", 0, 1, "5 * 9 = 44", Mark::Wrong),
            ("times tables", 0, 1, "44 = 45", Mark::Unclear),
        ] {
            assert_eq!(mark(t, l, n, typed), m, "{t}: {typed}");
        }
    }
}
