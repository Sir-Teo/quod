//! Units and quantities: reading them, and what they are in base units. [`table`] is the one table of units of the whole
//! program, [`math`] the arithmetic. One person owns these files; an area that misses a unit asks for it here.
use quod_expr::Expr;
use quod_num::Rat;
use std::collections::HashMap;
use std::sync::OnceLock;

pub mod math;
pub mod sum;
pub mod table;
use table::{COINS, PREFIXES, UNITS};

/// Powers of metre, kilogram, second, ampere, kelvin, mole, candela, radian, bit and money, counted in twelfths, so that
/// `MPa*m^(1/2)` for the toughness of a material and `nV/Hz^(1/2)` for noise are units like all others.
pub type Dim = [i32; 10];
/// The power 1.
pub const WHOLE: i32 = 12;
pub const NONE: Dim = [0; 10];
const ANGLE: usize = 7;
/// The same without the angle. Formulas count a radian as 1 (`arc = r angle`), and yet an angle is not taken for a number,
/// nor 60 turns a minute for 1 Hz.
pub fn si(d: Dim) -> Dim {
    let mut d = d;
    d[ANGLE] = 0;
    d
}
#[derive(Clone, Debug, PartialEq)]
pub struct Unit {
    /// In base units: the root of `factor * Pi^pi`, the square root for a `root` of 2. It is 1 for all but broken powers.
    pub factor: Rat,
    pub pi: i32,
    pub root: i32,
    /// What 0 of this unit is in base units: 273.15 for degrees Celsius, which are places on a scale and not amounts.
    pub zero: Rat,
    pub dim: Dim,
    /// The currency. One cannot be turned into another without a day and a rate, so they are kept apart.
    pub coin: Option<&'static str>,
}
const BASE: [&str; 10] = ["m", "kg", "s", "A", "K", "mol", "cd", "rad", "bit", "money"];

pub fn made(of: &str) -> Dim {
    let mut d = NONE;
    for p in of.split_whitespace() {
        let k = p.find(|c: char| c == '-' || c.is_ascii_digit()).unwrap_or(p.len());
        if let Some(b) = BASE.iter().position(|b| *b == &p[..k]) {
            d[b] += WHOLE * p[k..].parse::<i32>().unwrap_or(1);
        }
    }
    d
}
/// The factor of a unit in the table, and the power of pi in it.
pub fn factor(t: &str) -> (Rat, i32) {
    t.split_whitespace().fold((Rat::from(1), 0), |(r, pi), w| match (w, w.strip_suffix("/pi")) {
        ("pi", _) => (r, pi + 1),
        (_, Some(n)) => (&r * &number(n).expect("a number"), pi - 1),
        _ => (&r * &number(w).expect("a number"), pi),
    })
}
pub fn prefix(p: &(&str, &str, i32)) -> Rat {
    Rat::from(if p.0.ends_with('i') { 2 } else { 10 }).pow(p.2 as i64)
}
/// How many of the base unit there are in one of `name`, which has no pi in it: 1609.344 for miles. For the older parts of
/// the program, so that they have no figures of their own.
pub fn size(name: &str) -> Rat {
    one(name).filter(|u| u.pi == 0).unwrap_or_else(|| panic!("the unit {name} is not in the table")).factor
}
/// The rows by symbol as it is written, and by name in small letters. A prefix is taken off when a unit is looked up: written
/// out, all of them would be a thousand entries at every start, for a question that needs two.
struct Rows(HashMap<&'static str, usize>, HashMap<&'static str, usize>);
fn rows() -> &'static Rows {
    static T: OnceLock<Rows> = OnceLock::new();
    T.get_or_init(|| {
        let by = |names: fn(&(&'static str, &'static str, &'static str, &'static str, &'static str)) -> &'static str| UNITS.iter().enumerate().flat_map(|(k, u)| names(u).split(' ').filter(|n| !n.is_empty()).map(move |n| (n, k))).collect();
        Rows(by(|u| u.0), by(|u| u.1))
    })
}
fn row(k: usize, prefixed: Option<&(&str, &str, i32)>) -> Unit {
    let (ss, ns, f, of, _) = UNITS[k];
    let (factor, pi) = factor(f);
    let zero = match ns { "celsius" => Rat::frac(27315, 100), "fahrenheit" => Rat::frac(45967, 180), _ => Rat::zero() };
    Unit { factor: prefixed.map_or(factor.clone(), |p| &factor * &prefix(p)), pi, root: 1, zero, dim: made(of), coin: ss.starts_with('$').then_some("$") }
}
fn one(name: &str) -> Option<Unit> {
    let t = rows();
    // A prefix never hides a unit that has the name for itself: Pa, cd
    if let Some(k) = t.0.get(name) {
        return Some(row(*k, None));
    }
    let coin = match name { "€" => "EUR", "£" => "GBP", n => n };
    if let Some(c) = COINS.split(' ').find(|c| *c == coin) {
        return Some(Unit { factor: Rat::from(1), pi: 0, root: 1, zero: Rat::from(0), dim: made("money"), coin: Some(c) });
    }
    let with = |p: &&(&str, &str, i32), k: usize| UNITS[k].4.split(' ').any(|q| q == p.0);
    if let Some((k, p)) = PREFIXES.iter().find_map(|p| t.0.get(name.strip_prefix(p.0)?).filter(|k| with(&p, **k)).map(|k| (*k, p))) {
        return Some(row(k, Some(p)));
    }
    let name = name.to_lowercase();
    let plural = |n: &str| !n.ends_with('s') && !n.ends_with("et") && !matches!(n, "hertz" | "lux" | "inch");
    let find = |n: &str| t.1.get(n).or_else(|| n.strip_suffix('s').filter(|n| plural(n)).and_then(|n| t.1.get(n))).copied();
    find(&name).map(|k| row(k, None)).or_else(|| PREFIXES.iter().find_map(|p| find(name.strip_prefix(p.1)?).filter(|k| with(&p, *k)).map(|k| row(k, Some(p)))))
        .or_else(|| SLACK.iter().find(|s| s.0 == name).and_then(|s| one(s.1)))
}
/// Symbols typed without their capitals, where nothing else is meant by that. `mw` and `mpa` may be two things each.
const SLACK: &[(&str, &str)] = &[("v", "V"), ("kv", "kV"), ("w", "W"), ("kw", "kW"), ("kwh", "kWh"), ("wh", "Wh"), ("ma", "mA"), ("ah", "Ah"), ("mah", "mAh"), ("hz", "Hz"), ("khz", "kHz"), ("mhz", "MHz"), ("ghz", "GHz"), ("kj", "kJ"), ("hpa", "hPa"), ("kpa", "kPa")];
/// Units of several words as the one word that the table has: `fluid ounce`, `imperial pint`, `degrees celsius`.
pub fn spelled(t: &str) -> String {
    let mut s = format!(" {t} ");
    for (a, b) in table::PHRASES {
        // km/h^2 is no square of a speed
        let mut from = 0;
        while let Some(k) = s[from..].find(a).map(|k| k + from) {
            let rest = &s[k + a.len()..];
            let power = b.ends_with("ph") && (rest.starts_with(['^', '²', '³', '*']) || rest.starts_with(" squared") || rest.starts_with(" cubed"));
            if !power {
                s.replace_range(k..k + a.len(), b);
            }
            from = k + if power { a.len() } else { b.len() };
        }
    }
    for (a, b) in table::SIZES {
        if !s.contains(a) {
            continue;
        }
        for u in ["gallon", "quart", "pint", "fluidounce", "floz", "cup"] {
            s = s.replace(&format!(" {a} {u}"), &format!(" {}{u}", if u == "cup" { "" } else { b }));
        }
    }
    s.replace("ukfloz", "ukfluidounce").trim().to_string()
}
/// A power as it is written: `2`, `-1`, `(1/2)`, `(-3/2)`, in twelfths.
fn twelfths(t: &str) -> Option<i32> {
    let t = t.trim();
    let t = t.strip_prefix('(').map_or(Some(t), |t| t.strip_suffix(')'))?;
    let (p, q) = t.split_once('/').unwrap_or((t, "1"));
    let (p, q) = (p.trim().parse::<i32>().ok().filter(|p| p.abs() < 100)?, q.trim().parse::<i32>().ok().filter(|q| (1..=WHOLE).contains(q) && WHOLE % q == 0)?);
    Some(p * WHOLE / q).filter(|p| p.abs() < 9 * WHOLE)
}
/// `kg*m^2/s^2`, `J/(mol*K)`, `km per hour`, `m²`, `MPa*m^(1/2)`: the parts with their powers in twelfths.
fn factors(t: &str) -> Option<Vec<(String, i32)>> {
    // One word, as most are, and thousands of them in one question: every word of it, for every formula that it could mean
    if t != "1" && !t.is_empty() && !t.contains("sqrt") && !t.contains([' ', '-', '.', '²', '³', '·', '*', '/', '^', '√', '(', ')']) && !t.contains(char::is_whitespace) {
        return Some(vec![(t.to_string(), WHOLE)]);
    }
    let mut t = if t.contains([' ', '-', '.']) { spelled(t) } else { t.to_string() };
    // m/s and kg*m^2 have nothing to replace
    if t.contains([' ', '²', '³', '·', '√']) || t.contains("sqrt") || t.contains("**") || t.contains("/*") {
        t = t.replace("degrees ", "").replace("degree ", "").replace(" per ", "/").replace('²', "^2").replace('³', "^3").replace('·', "*").replace(" squared", "^2").replace(" cubed", "^3").replace("sqrt", "√").replace(" √", "√").replace('√', "*√").replace("**", "*").replace("/*", "/");
    }
    let t = t.trim_start_matches('*').to_string();
    let (mut v, mut sign, mut deep, mut word) = (vec![], vec![1i32], 1, String::new());
    let mut end = |w: &mut String, s: i32| -> Option<()> {
        let w = std::mem::take(w);
        let (n, p) = w.trim().split_once('^').map_or(Some((w.trim(), WHOLE)), |(n, p)| Some((n.trim(), twelfths(p)?)))?;
        // MPa √m
        let (n, p) = n.strip_prefix('√').map_or((n, p), |n| (n.trim_start_matches('(').trim_end_matches(')').trim(), p / 2));
        // square feet, cubic metres
        let (n, p) = [("square ", 2), ("sq ", 2), ("cubic ", 3)].iter().find_map(|(w, k)| Some((n.strip_prefix(w)?, k * p))).unwrap_or((n, p));
        if n != "1" {
            v.push((n.to_string(), s * p));
        }
        (!n.is_empty()).then_some(())
    };
    let mut open = false;
    for c in t.chars() {
        match c {
            c if word.contains("^(") && !word.ends_with(')') || word.starts_with("√(") && !word.ends_with(')') => word.push(c),
            '(' if word.ends_with('^') || word == "√" => word.push(c),
            '*' | '/' => {
                if !std::mem::take(&mut open) { end(&mut word, deep)? }
                deep = if c == '/' { -*sign.last()? } else { *sign.last()? };
            }
            '(' if word.trim().is_empty() => { sign.push(deep); }
            ')' if sign.len() > 1 => {
                if !std::mem::take(&mut open) { end(&mut word, deep)? }
                sign.pop();
                open = true;
            }
            c if open && !c.is_whitespace() => return None,
            c => word.push(c),
        }
    }
    if !open { end(&mut word, deep)? }
    (sign.len() == 1).then_some(v)
}
/// `None` if a part is not known, or if a scale with its own 0 stands beside other units: write J/K, not J/degC.
pub fn unit(t: &str) -> Option<Unit> {
    let mut u = Unit { factor: Rat::from(1), pi: 0, root: 1, zero: Rat::from(0), dim: NONE, coin: None };
    if t.is_empty() {
        return Some(u);
    }
    // One word is what most units are
    if t != "1" && !t.contains("sqrt") && t.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return one(t);
    }
    let f = factors(t)?;
    if let [(n, WHOLE)] = &f[..] {
        return one(n);
    }
    u.root = f.iter().map(|x| WHOLE / gcd(x.1, WHOLE)).fold(1, |a, b| a / gcd(a, b) * b);
    for (n, p) in f {
        let v = one(&n).filter(|v| v.zero.is_zero())?;
        let k = p * u.root / WHOLE;
        u.factor = &u.factor * &v.factor.pow(k as i64);
        u.pi += k * v.pi;
        (0..10).for_each(|k| u.dim[k] += p * v.dim[k] / WHOLE);
        match (u.coin, v.coin) { (Some(a), Some(b)) if a != b => return None, (None, c) => u.coin = c, _ => {} }
    }
    Some(u)
}
fn gcd(a: i32, b: i32) -> i32 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b > 0 {
        (a, b) = (b, a % b);
    }
    a.max(1)
}
impl Unit {
    fn scale(&self) -> Expr {
        let f = Expr::rat(self.factor.clone());
        let f = if self.pi == 0 { f } else { Expr::call("Times", vec![f, Expr::call("Power", vec![Expr::sym("Pi"), Expr::from(self.pi as i64)])]) };
        if self.root == 1 { f } else { Expr::call("Power", vec![f, Expr::frac(1, self.root as i64)]) }
    }
    /// So many of this unit, in base units.
    pub fn base(&self, v: Expr) -> Expr {
        let v = Expr::call("Times", vec![v, self.scale()]);
        if self.zero.is_zero() { v } else { Expr::call("Plus", vec![v, Expr::rat(self.zero.clone())]) }
    }
    /// So much in base units, as a number of this unit.
    pub fn show(&self, v: Expr) -> Expr {
        let v = if self.zero.is_zero() { v } else { Expr::call("Plus", vec![v, Expr::rat(-&self.zero)]) };
        Expr::call("Times", vec![v, Expr::call("Power", vec![self.scale(), Expr::from(-1)])])
    }
}
/// A typed number: digits with one point, a fraction, or 7e12. The machine-readable fields of tables have this form too.
pub fn number(t: &str) -> Option<Rat> {
    if let Some((a, b)) = t.split_once('/') {
        return Some(&number(a)? * &number(b).filter(|b| !b.is_zero())?.recip());
    }
    let (t, ten) = t.split_once(['e', 'E']).map_or(Some((t, 0)), |(t, e)| Some((t, e.parse::<i32>().ok().filter(|e| e.abs() < 400)?)))?;
    let (sign, t) = t.strip_prefix('-').map_or((false, t), |t| (true, t));
    let (whole, frac) = t.split_once('.').unwrap_or((t, ""));
    if whole.len() + frac.len() == 0 || !(whole.bytes().chain(frac.bytes())).all(|c| c.is_ascii_digit()) {
        return None;
    }
    let digits = format!("{whole}{frac}");
    let digits = match digits.parse::<i64>() { Ok(n) => Rat::from(n), Err(_) => quod_expr::parse(&digits).ok()?.as_rat()? };
    let r = &digits * &Rat::from(10).pow(ten as i64 - frac.len() as i64);
    Some(if sign { -&r } else { r })
}
/// Is it one? Without the cost of making it, for tables with many rows.
pub fn is_number(t: &str) -> bool {
    let b = t.strip_prefix('-').unwrap_or(t).as_bytes();
    let (m, e) = b.iter().position(|c| matches!(c, b'e' | b'E')).map_or((b, None), |k| (&b[..k], Some(&b[k + 1..])));
    let digits = |b: &[u8]| b.iter().any(u8::is_ascii_digit) && b.iter().all(|c| c.is_ascii_digit() || *c == b'.') && b.iter().filter(|c| **c == b'.').count() < 2;
    digits(m) && e.is_none_or(|e| { let e = e.strip_prefix(b"-").or(e.strip_prefix(b"+")).unwrap_or(e); !e.is_empty() && e.len() < 4 && e.iter().all(u8::is_ascii_digit) })
}
pub fn exact(t: &str) -> Option<Expr> {
    number(t).map(Expr::rat)
}
/// As people type it: also `1,234,567` and `3.2 ± 0.1`. In a table a comma would be a mistake.
pub fn typed(t: &str) -> Option<Expr> {
    if let Some((v, s)) = t.split_once('±').or_else(|| t.split_once("+/-")) {
        let (v, s) = (typed(v.trim())?, typed(s.trim()).filter(|s| s.is_number())?);
        return Some(Expr::call("Around", vec![v, s])).filter(is_around);
    }
    let whole = t.split(['.', 'e', '/']).next().unwrap_or("").trim_start_matches('-');
    if whole.contains(',') {
        let mut p = whole.split(',');
        let first = p.next().is_some_and(|f| (1..4).contains(&f.len()));
        return if first && p.all(|g| g.len() == 3) { exact(&t.replace(',', "")) } else { None };
    }
    exact(t)
}
/// `Around[3.2, 0.1, {{"4", 0.1}}]`: a number, its standard error, and how much of the error each measurement brings in,
/// with the sign of its slope. As it is typed, `Around[3.2, 0.1]` is a question that makes a new measurement.
pub fn is_around(e: &Expr) -> bool {
    let size = |s: &Expr| s.as_rat().is_some_and(|s| !s.is_neg()) || s.as_real().is_some_and(|s| s >= 0.0);
    match e.args_of("Around") {
        Some([v, s]) => v.is_number() && size(s),
        Some([v, s, from]) => v.is_number() && size(s) && from.args_of("List").is_some_and(|l| l.iter().all(|x| matches!(x.args_of("List"), Some([n, k]) if n.as_str().is_some() && k.is_number()))),
        _ => false,
    }
}
/// A measured value counts as its middle where only the size matters: whether a time is above 0 cannot be decided of a range.
pub fn middle(e: &Expr) -> Expr {
    e.rebuild_with(&|t| t.args_of("Around").and_then(|a| a.first().cloned()), &mut |t| t)
}
pub fn quantity(v: Expr, unit: &str) -> Expr {
    if unit.is_empty() { v } else { Expr::call("Quantity", vec![v, Expr::str(unit)]) }
}
/// The unit of a quantity; a plain number has the empty one.
pub fn of(e: &Expr) -> Option<Unit> {
    match e.args_of("Quantity") {
        Some([_, u]) => unit(u.as_str()?),
        _ if e.head_name() == Some("Quantity") => None,
        _ => unit(""),
    }
}
/// The one name of a unit that came out of a product: `J` for `kg*m^2/s^2`, `W` for `V*A`. `N*m` stays, because it may be a
/// torque, and so does `kW*h`.
pub fn named(u: &str) -> Option<&'static str> {
    let d = unit(u).filter(|_| u.contains(['*', '/', '^']))?.dim;
    ["N", "Pa", "J", "W", "V", "ohm"].into_iter().find(|n| unit(n).is_some_and(|k| k.dim == d) && (*n != "J" || factors(u).is_some_and(|f| f.iter().any(|f| matches!(&f.0[..], "kg" | "g")))))
}
/// `Quantity[v, u]` as `v` in base units, with its dimension.
pub fn base(e: &Expr) -> Option<(Expr, Dim)> {
    let u = of(e)?;
    Some((if e.head_name() == Some("Quantity") { u.base(e.args()[0].clone()) } else { e.clone() }, u.dim))
}
pub fn is(e: &Expr) -> bool {
    matches!(e.args_of("Quantity"), Some([v, u]) if u.as_str().is_some_and(|u| !u.is_empty() && unit(u).is_some()) && v.as_str().is_none() && !v.is_list())
}
/// `m2` and `m/s2` as people type them, with the sign of the power put in. 6ft2 is the height of a person, and 60 ft2 an area.
fn powers(n: &str, u: &str) -> String {
    if !u.contains(['2', '3']) || u.contains(['^', ' ']) {
        return u.into();
    }
    let one = |p: &str| match p.split_at_checked(p.len().saturating_sub(1)) {
        Some((name @ ("m" | "cm" | "mm" | "dm" | "km" | "in" | "yd" | "mi" | "s" | "ft"), k @ ("2" | "3"))) if name != "ft" || k == "3" || n.len() > 1 => format!("{name}^{k}"),
        _ => p.into(),
    };
    u.split('/').map(one).collect::<Vec<_>>().join("/")
}
/// `3 m/s`, `€5`, `-4 degC`, `5 ft 10 in`, `3.2 ± 0.1 m`
pub fn read(t: &str) -> Option<Expr> {
    let t = t.trim();
    // "after a day": one of them
    if let Some(u) = t.strip_prefix("a ").or(t.strip_prefix("an ")).filter(|u| matches!(*u, "second" | "minute" | "hour" | "day" | "week" | "month" | "year")) {
        return Some(quantity(Expr::from(1), u));
    }
    if let Some((c, v)) = t.chars().next().filter(|c| matches!(c, '€' | '£' | '$')).and_then(|c| Some((c, typed(t[c.len_utf8()..].trim())?))) {
        return Some(quantity(v, if c == '€' { "EUR" } else if c == '£' { "GBP" } else { "$" }));
    }
    let digit = |c: char| c.is_ascii_digit() || matches!(c, '.' | '-' | '/' | ',');
    let is_number = |c: char| digit(c) || matches!(c, '±' | '+' | ' ');
    let mut k = t.find(|c| !is_number(c))?;
    // 7e12 kg, and not 7 eV
    if t[k..].starts_with('e') && t[..k].ends_with(|c: char| c.is_ascii_digit()) {
        let n = t[k + 1..].strip_prefix('-').map_or(0, |_| 1) + 1;
        let more = t[k + n..].bytes().take_while(u8::is_ascii_digit).count();
        k += if more > 0 { n + more } else { 0 };
    }
    let (n, u) = (t[..k].trim_end(), t[k..].trim());
    // 1/s is no second
    if n.ends_with('/') { return None }
    let u = &powers(n, u);
    // 5 v is said back as 5 V
    let u = SLACK.iter().find(|s| s.0 == *u).map_or(&u[..], |s| s.1);
    if let Some(m) = u.find(|c: char| c.is_ascii_digit()).filter(|m| *m > 0 && !u[..*m].ends_with(['^', '(', '-', '*', '/'])) {
        return several(n, &u[..m], &u[m..]);
    }
    unit(u).filter(|_| !u.is_empty())?;
    Some(quantity(typed(n)?, u))
}
/// `KineticEnergy[2 kg, 3 m/s]` with each argument in units written out, as `Quantity[2, "kg"]`. `own` says whether a name
/// before a bracket is a function that takes such arguments, `valued` whether a word stands for something else here.
/// `None` if there is nothing of the kind, and the text is what it is.
pub fn arguments(t: &str, own: &dyn Fn(&str) -> bool, valued: &dyn Fn(&str) -> bool) -> Option<String> {
    let head = t.match_indices('[').any(|(k, _)| own(t[..k].rsplit(|c: char| !c.is_alphanumeric()).next().unwrap_or("")));
    if !head || t.len() > 4000 {
        return None;
    }
    // In `Curve[{Cos[t], 4 t}, t]` the t is a letter, because it stands alone in the same call
    let alone = alone(t);
    let valued = &|w: &str| alone.contains(&w) || valued(w);
    // A notebook sends what it has understood, and there `2 kg` is a product
    if t.contains("Times[") {
        let mut changed = false;
        let e = quod_expr::parse(t).ok()?.rebuild_with(&|_| None, &mut |e| {
            if !e.head_name().is_some_and(own) {
                return e;
            }
            let v = e.args().iter().map(|a| product(a, valued).inspect(|_| changed = true).unwrap_or(a.clone())).collect();
            Expr::apply(e.head().clone(), v)
        });
        return changed.then(|| e.to_string());
    }
    let mut out = String::with_capacity(t.len());
    let (mut from, mut quoted, mut changed) = (0, false, false);
    let mut piece = |p: &str| -> String {
        let q = p.trim();
        let is = q.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '-' | '.' | '€' | '£' | '$')) && !q.split(|c: char| !c.is_alphabetic()).any(|w| !w.is_empty() && valued(w));
        match read(q).filter(|e| is && self::is(e)) {
            Some(e) => { changed = true; p.replacen(q, &e.to_string(), 1) }
            None => p.into(),
        }
    };
    for (k, c) in t.char_indices() {
        quoted ^= c == '"';
        if !quoted && matches!(c, '[' | ']' | '{' | '}' | ',' | '>') {
            out += &piece(&t[from..k]);
            out.push(c);
            from = k + 1;
        }
    }
    out += &piece(&t[from..]);
    changed.then_some(out)
}
/// The words that are an argument or an element by themselves, and no factor in `Times[2, kg]`.
fn alone(t: &str) -> Vec<&str> {
    let (mut heads, mut out, mut from) = (vec![], vec![], 0);
    for (k, c) in t.char_indices().filter(|x| matches!(x.1, '[' | ']' | '{' | '}' | ',')) {
        let w = t[from..k].trim();
        if matches!(c, '[' | '{') { heads.push(if c == '[' { w } else { "" }) } else if !w.is_empty() && w.chars().all(char::is_alphabetic) && !heads.last().is_some_and(|h| matches!(*h, "Times" | "Power" | "Plus")) { out.push(w) }
        if matches!(c, ']' | '}') { heads.pop(); }
        from = k + 1;
    }
    out
}
/// `Times[3, m, Power[s, -1]]` as 3 m/s, if the letters stand for nothing else here.
fn product(e: &Expr, valued: &dyn Fn(&str) -> bool) -> Option<Expr> {
    fn put(e: &Expr, p: i64, n: &mut Expr, u: &mut Vec<(String, i64)>, valued: &dyn Fn(&str) -> bool) -> Option<()> {
        match (e.as_sym(), e.args_of("Times"), e.args_of("Power")) {
            (Some(s), ..) if !valued(s.name()) => u.push((s.name().into(), p)),
            (_, Some(v), _) => v.iter().try_for_each(|x| put(x, p, n, u, valued))?,
            (.., Some([b, k])) => put(b, p * k.as_int()?.to_i64()?, n, u, valued)?,
            _ if e.is_number() && p == 1 && n.is_int(1) => *n = e.clone(),
            _ => return None,
        }
        Some(())
    }
    let (mut n, mut u) = (Expr::from(1), vec![]);
    put(e, 1, &mut n, &mut u, valued)?;
    // m/s, and s^-1 where nothing stands above the line
    u.sort_by_key(|x| x.1 < 0);
    let above = u.first().is_some_and(|x| x.1 > 0);
    let u = u.iter().enumerate().fold(String::new(), |t, (k, (n, p))| {
        let (sign, p) = if above && *p < 0 { ("/", -p) } else { (if k > 0 { "*" } else { "" }, *p) };
        t + sign + n + &if p == 1 { String::new() } else { format!("^{p}") }
    });
    (!u.is_empty() && unit(&u).is_some()).then(|| quantity(n, &u))
}
/// `5 ft 10 in` and `1 h 30 min` as so many of the last and smallest one; `5'10"` is feet and inches.
fn several(n: &str, first: &str, rest: &str) -> Option<Expr> {
    let name = |u: &str| match u.trim().trim_end_matches(',').trim_end_matches(" and") { "'" | "′" => "ft".to_string(), "\"" | "″" => "in".to_string(), u => u.to_string() };
    let k = rest.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '/')))?;
    let last = rest[k..].find(|c: char| c.is_ascii_digit()).map(|j| j + k);
    let small = match last { Some(m) => several(&rest[..k], &rest[k..m], &rest[m..])?, None => quantity(exact(rest[..k].trim()).filter(|v| v.as_rat().is_some_and(|v| !v.is_neg()))?, &name(&rest[k..])) };
    let (a, b) = (unit(&name(first))?, of(&small)?);
    let (big, v) = (exact(n.trim()).and_then(|v| v.as_rat())?, small.args().first()?.as_rat()?);
    // Each part has to be less than one of the part before it, and temperatures do not come in parts
    let ratio = &a.factor * &b.factor.recip();
    if a.dim != b.dim || a.pi != b.pi || a.coin.is_some() || !a.zero.is_zero() || !b.zero.is_zero() || v >= ratio || big.is_neg() || !big.is_int() {
        return None;
    }
    Some(quantity(Expr::rat(&(&big * &ratio) + &v), small.args()[1].as_str()?))
}
/// What somebody who types without the shift key can only mean, once it is known what is measured.
const SMALL: &str = "W kW GW Wh kWh MWh GWh J kJ V kV A mAh Ah N kN Hz kHz MHz GHz Pa hPa kPa bar K";
/// As `read`, where a kind with this unit is wanted: `25 C` is a temperature there, and not a charge, and `0.8 c` a speed.
pub fn read_as(t: &str, wanted: &str) -> Option<Expr> {
    let short = |s: &str| t.trim().strip_suffix(s).and_then(|n| typed(n.trim().trim_end_matches('°').trim()));
    let fits = |e: &Expr| of(e).is_some_and(|u| unit(wanted).is_some_and(|w| w.dim == u.dim));
    // 50 N m is a torque where one is wanted
    let spaced = || t.trim().split_once(' ').filter(|x| x.1.contains(' ')).and_then(|(n, u)| read(&format!("{n} {}", u.replace(' ', "*"))));
    // 2 kw and 230 v: small letters are no mistake where only one unit can be meant. mw, mpa and ma stay open: each is two
    let small = || {
        let (n, u) = t.trim().split_at(t.trim().find(|c: char| c.is_ascii_alphabetic())?);
        let k = SMALL.split(' ').find(|s| s.to_lowercase() == u)?;
        Some(quantity(typed(n.trim())?, k))
    };
    let e = read(t).filter(fits).or_else(|| spaced().filter(fits)).or_else(|| small().filter(fits));
    if e.is_none() && unit(wanted).is_some_and(|u| u.dim == made("K")) {
        return short("C").or(short("c")).map(|v| quantity(v, "degC")).or_else(|| short("F").or(short("f")).map(|v| quantity(v, "degF"))).or_else(|| short("k").map(|v| quantity(v, "K")));
    }
    // A small c alone is no unit: it could as well be cents or a letter
    if e.is_none() && unit(wanted).is_some_and(|u| u.dim == made("m s-1")) {
        return t.trim().strip_suffix('c').and_then(|n| exact(n.trim())).and_then(|v| v.as_rat()).map(|v| quantity(Expr::rat(&v * &Rat::from(299792458)), "m/s"));
    }
    e
}
/// A formula with its constants of nature in base units.
pub fn plain(e: &Expr) -> Expr {
    e.rebuild_with(&|t| if t.head_name() == Some("Quantity") { base(t).map(|b| b.0) } else { None }, &mut |t| t)
}
#[cfg(test)]
mod tests {
    use super::*;
    /// To the base units of the SI and back gives the same fraction, for every unit without pi, and each measure has the same
    /// number of smaller ones in both systems but for the fluid ounces.
    #[test]
    fn to_the_si_and_back() {
        let start = Rat::frac(355, 113);
        let mut seen = 0;
        for (ss, ns, ..) in UNITS {
            for n in ss.split(' ').chain(ns.split(' ')).filter(|n| !n.is_empty()) {
                let Some(u) = unit(n) else { continue };
                let there = &(&start * &u.factor) + &u.zero;
                assert!(&(&there - &u.zero) / &u.factor == start, "{n}");
                seen += 1;
            }
        }
        assert!(seen > 250, "{seen}");
        let size = |n: &str| unit(n).unwrap_or_else(|| panic!("no unit {n}")).factor;
        for uk in ["", "uk"] {
            for (big, small, n) in [("gallon", "pint", 8), ("gallon", "quart", 4), ("quart", "pint", 2), ("pint", "fluidounce", if uk.is_empty() { 16 } else { 20 })] {
                assert!(&size(&format!("{uk}{big}")) / &size(&format!("{uk}{small}")) == Rat::from(n), "{uk} {big} {small}");
            }
        }
        // 4.54609 litres, as the Weights and Measures Act 1985 says, and 231 cubic inches
        assert!(size("ukgallon") == Rat::frac(454609, 100000000) && size("gallon") == &(&(&size("inch") * &size("inch")) * &size("inch")) * &Rat::from(231));
    }
    /// Every symbol and every name with each of its prefixes, written out, is what the lookup finds.
    #[test]
    fn found_without_the_whole_list() {
        let (mut sym, mut names) = (HashMap::new(), HashMap::new());
        for (ss, ns, f, of, pre) in UNITS {
            let (factor, pi) = factor(f);
            let zero = match *ns { "celsius" => Rat::frac(27315, 100), "fahrenheit" => Rat::frac(45967, 180), _ => Rat::zero() };
            let u = Unit { factor, pi, root: 1, zero, dim: made(of), coin: ss.starts_with('$').then_some("$") };
            let plural = |n: &str| !n.ends_with('s') && !n.ends_with("et") && !matches!(n, "hertz" | "lux" | "inch");
            let by: Vec<_> = PREFIXES.iter().filter(|p| pre.split(' ').any(|q| q == p.0)).map(|p| (p.0, p.1, Unit { factor: &u.factor * &prefix(p), ..u.clone() })).collect();
            for s in ss.split(' ').filter(|s| !s.is_empty()) {
                sym.insert(s.to_string(), u.clone());
                // A prefix never hides a unit that has the name for itself: Pa, cd
                by.iter().for_each(|(p, _, v)| { sym.entry(format!("{p}{s}")).or_insert(v.clone()); });
            }
            for n in ns.split(' ').filter(|n| !n.is_empty()) {
                for end in if plural(n) { &["", "s"][..] } else { &[""] } {
                    names.insert(format!("{n}{end}"), u.clone());
                    by.iter().for_each(|(_, p, v)| { names.insert(format!("{p}{n}{end}"), v.clone()); });
                }
            }
        }
        for c in COINS.split(' ') {
            sym.insert(c.into(), Unit { factor: Rat::from(1), pi: 0, root: 1, zero: Rat::from(0), dim: made("money"), coin: Some(c) });
        }
        for (s, c) in [("€", "EUR"), ("£", "GBP")] {
            let u = sym[c].clone();
            sym.insert(s.into(), u);
        }
        assert!(sym.len() + names.len() > 1300);
        for (n, u) in &sym {
            assert_eq!(one(n).as_ref(), Some(u), "{n}");
        }
        for (n, u) in names.iter().filter(|n| !sym.contains_key(n.0)) {
            assert_eq!(one(n).as_ref(), Some(u), "{n}");
            assert_eq!(one(&n.to_uppercase()).is_some(), true, "{n}");
        }
        for n in ["", "s s", "kin", "Kg", "MM", "mft", "kft", "microns", "kilofoot", "hertzs", "feets", "eur", "k€", "1"] {
            assert_eq!(one(n).as_ref(), sym.get(n).or_else(|| names.get(&n.to_lowercase())), "{n}");
        }
    }
}
