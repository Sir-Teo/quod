//! What people type about beams, trusses, frames and shapes, cut into numbers with units, words and points. A word that
//! nobody here knows makes the whole text not understood: it could be the one that matters.
use quod_area::unit::{self, quantity};
use quod_expr::Expr;
use quod_num::Rat;

/// Whether a text has a number and one of these pieces, which the kinds name as their signs.
pub fn signed(t: &str, any: &[&str]) -> bool {
    let t = quod_area::fold(t);
    t.contains(|c: char| c.is_ascii_digit()) && any.iter().any(|w| t.contains(w))
}
pub fn int(n: i64) -> Rat {
    Rat::from(n)
}
pub fn rule(name: &str, v: Expr) -> Expr {
    Expr::call("Rule", vec![Expr::str(name), v])
}
pub fn list(v: Vec<Expr>) -> Expr {
    Expr::list(v)
}
pub fn rat(n: Rat, u: &str) -> Expr {
    if u.is_empty() { Expr::rat(n) } else { quantity(Expr::rat(n), u) }
}
/// A quantity in metres, newtons, pascals and their products.
pub fn si(e: &Expr) -> Option<Rat> {
    let u = unit::of(e).filter(|u| u.pi == 0 && u.root == 1 && u.zero.is_zero())?;
    let v = &e.args_of("Quantity")?[0];
    Some(&v.as_rat().or_else(|| v.as_real().and_then(Rat::from_f64))? * &u.factor)
}
pub fn is(e: &Expr, like: &str) -> bool {
    si(e).is_some() && unit::of(e).map(|u| u.dim) == unit::unit(like).map(|u| u.dim)
}
pub fn over(e: &Expr, like: &str) -> bool {
    is(e, like) && si(e).is_some_and(|x| !x.is_neg() && !x.is_zero())
}
/// So much in base units, in this unit.
pub fn per(x: &Rat, u: &str) -> Rat {
    unit::unit(u).map_or_else(|| x.clone(), |u| x * &u.factor.recip())
}
/// So many figures that count. What needs no more than that stays as it is.
pub fn figures(x: &Rat, n: i32) -> Rat {
    if x.is_zero() { return x.clone() }
    let ten = int(10).pow((n - 1 - x.abs().to_f64().log10().floor() as i32) as i64);
    let r = &Rat::from((&(&x.abs() * &ten) + &Rat::frac(1, 2)).floor()) * &ten.recip();
    if x.is_neg() { -&r } else { r }
}
pub fn near(x: f64) -> Rat {
    Rat::from_f64(x).unwrap_or_else(Rat::zero)
}
/// In the first of these units, written from large to small, in which it is not below 1, to five figures.
pub fn best(x: &Rat, units: &[&str]) -> Expr {
    let u = if x.is_zero() { units[0] } else { units.iter().find(|u| per(&x.abs(), u) >= Rat::one()).or(units.last()).copied().unwrap_or("") };
    rat(figures(&per(x, u), 5), u)
}
/// As a sentence says it: `1.25 mm`.
pub fn show(e: &Expr) -> String {
    match e.args_of("Quantity") {
        Some([v, u]) => format!("{} {}", show(v), u.as_str().unwrap_or("").replace("^2", "\u{b2}").replace("^3", "\u{b3}").replace("^4", "\u{2074}").replace('*', " ")),
        _ => e.as_rat().map_or_else(|| e.to_string(), |r| decimal(&r)),
    }
}
pub fn decimal(r: &Rat) -> String {
    let x = r.to_f64();
    if r.is_int() && x.abs() < 1e15 { return r.to_string() }
    let t = format!("{:.*}", (5 - x.abs().max(1e-12).log10().floor() as i32).clamp(0, 12) as usize, x);
    if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.').into() } else { t }
}

#[derive(Clone, Debug, PartialEq)]
pub enum T {
    Num(Rat),
    /// With its unit, as it was typed
    Of(Expr),
    Word(String),
    /// A joint with its name and place, `A(0, 3)`
    Joint(String, Rat, Rat),
}
/// How people write units without the shift key: kn is no knot beside a beam.
const UNITS: &[(&str, &str)] = &[
    ("kn/m", "kN/m"), ("n/m", "N/m"), ("n/mm", "N/mm"), ("lb/ft", "lbf/ft"), ("lbs/ft", "lbf/ft"), ("lbf/ft", "lbf/ft"), ("plf", "lbf/ft"),
    ("kn", "kN"), ("mn", "MN"), ("n", "N"), ("newton", "N"), ("newtons", "N"), ("kilonewton", "kN"), ("kilonewtons", "kN"), ("lbf", "lbf"), ("lb", "lbf"), ("lbs", "lbf"), ("pound", "lbf"), ("pounds", "lbf"),
    ("mm", "mm"), ("cm", "cm"), ("m", "m"), ("metre", "m"), ("metres", "m"), ("meter", "m"), ("meters", "m"), ("in", "in"), ("inch", "in"), ("inches", "in"), ("\"", "in"), ("ft", "ft"), ("foot", "ft"), ("feet", "ft"), ("'", "ft"),
    ("gpa", "GPa"), ("mpa", "MPa"), ("cm4", "cm^4"), ("cm^4", "cm^4"), ("mm4", "mm^4"), ("mm^4", "mm^4"), ("m^4", "m^4"), ("in4", "in^4"), ("in^4", "in^4"),
];
/// What a mass weighs: kilograms and tonnes stand for a force here.
fn weight(n: &Rat, u: &str) -> Option<Expr> {
    let g = Rat::frac(980665, 100000);
    match u { "kg" | "kilo" | "kilos" | "kilograms" => Some(rat(n * &g, "N")), "t" | "ton" | "tons" | "tonne" | "tonnes" => Some(rat(n * &g, "kN")), "kg/m" => Some(rat(n * &g, "N/m")), _ => None }
}
const COUNTS: &[&str] = &["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten"];
pub fn tokens(t: &str) -> Option<Vec<T>> {
    let t = quod_area::fold(&t.replace('×', " x ").replace('²', "^2").replace('⁴', "^4").replace(['”', '“', '″'], "\"").replace(['’', '′'], "'").replace('·', "*").replace('−', "-"));
    let t = t.replace(" kn per m", " kn/m").replace(" per metre", "/m").replace(" per meter", "/m").replace(" per foot", "/ft").replace(" kn / m", " kn/m");
    let c: Vec<char> = t.chars().collect();
    let gap = |c: char| c.is_whitespace() || matches!(c, ',' | ';' | ':' | '=' | '?');
    let (mut out, mut k) = (vec![], 0);
    while k < c.len() {
        if gap(c[k]) { k += 1; continue }
        let digit = |k: usize| c.get(k).is_some_and(char::is_ascii_digit);
        if c[k] == '(' {
            let end = c[k..].iter().position(|c| *c == ')')? + k;
            let inside: String = c[k + 1..end].iter().collect();
            let v: Vec<Rat> = inside.split([',', ';']).map(|x| metres(x.trim())).collect::<Option<_>>()?;
            let [x, y] = <[Rat; 2]>::try_from(v).ok()?;
            let Some(T::Word(name)) = out.pop() else { return None };
            if !is_name(&name) { return None }
            out.push(T::Joint(name.to_uppercase(), x, y));
            k = end + 1;
            continue;
        }
        if digit(k) || matches!(c[k], '.' | '-') && digit(k + 1) {
            let from = k;
            k += 1;
            while digit(k) || matches!(c.get(k), Some('.' | '/')) && digit(k + 1) { k += 1 }
            let n = Rat::parse(&c[from..k].iter().collect::<String>())?;
            let mut s = k;
            while c.get(s).is_some_and(|c| *c == ' ' || *c == '-') { s += 1 }
            let mut e = s;
            while e < c.len() && !gap(c[e]) && !matches!(c[e], '-' | '(') { e += 1 }
            let word: String = c[s..e].iter().collect::<String>().trim_end_matches('.').into();
            // "2 kn in the middle" has no inches, and "3 m" may be followed by "x"
            let next: String = c[e..].iter().collect::<String>().trim_start().into();
            let lone = word == "in" && (next.starts_with("the ") || next.starts_with("each ") || next.starts_with("middle"));
            if let Some(u) = UNITS.iter().find(|u| u.0 == word).filter(|_| !lone) { k = e; out.push(T::Of(rat(n, u.1))) }
            else if let Some(w) = weight(&n, &word) { k = e; out.push(T::Of(w)) }
            else {
                out.push(T::Num(n));
                if c.get(k) == Some(&'x') && (digit(k + 1) || c.get(k + 1) == Some(&' ')) { out.push(T::Word("x".into())); k += 1 }
            }
            if c.get(k) == Some(&'x') && (digit(k + 1) || c.get(k + 1) == Some(&' ')) { out.push(T::Word("x".into())); k += 1 }
            continue;
        }
        let from = k;
        while k < c.len() && !gap(c[k]) && c[k] != '(' { k += 1 }
        let w: String = c[from..k].iter().collect::<String>().trim_end_matches('.').into();
        // "two-span" and "l-shaped" are two words each
        for w in w.split('-').filter(|w| !w.is_empty()) {
            match COUNTS.iter().position(|c| *c == w) { Some(n) => out.push(T::Num(int(n as i64))), None => out.push(T::Word(w.into())) }
        }
    }
    Some(out)
}
/// "4", "4 m", "250 cm" as metres.
fn metres(t: &str) -> Option<Rat> {
    let k = t.find(|c: char| c.is_alphabetic()).unwrap_or(t.len());
    let n = Rat::parse(t[..k].trim())?;
    let u = t[k..].trim();
    if u.is_empty() { return Some(n) }
    let u = UNITS.iter().find(|x| x.0 == u)?.1;
    si(&rat(n, u)).filter(|_| is(&rat(Rat::one(), u), "m"))
}
/// A joint is called by a letter, with a number behind it if there are many.
pub fn is_name(t: &str) -> bool {
    let mut c = t.chars();
    c.next().is_some_and(|c| c.is_ascii_alphabetic()) && c.as_str().len() < 3 && c.all(|c| c.is_ascii_digit())
}
pub fn length(t: &T) -> Option<&Expr> {
    match t { T::Of(e) if is(e, "m") => Some(e), _ => None }
}
pub fn word(t: Option<&T>) -> &str {
    match t { Some(T::Word(w)) => w, _ => "" }
}
/// The units in which somebody thinks who typed this length.
pub fn feet(e: &Expr) -> bool {
    e.args_of("Quantity").is_some_and(|a| matches!(a[1].as_str(), Some("ft" | "in")))
}
