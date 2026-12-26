//! What people type about beams, bars and sections, cut into numbers with their units and words. A word that nobody here
//! knows makes the whole text not understood: it could be the one that matters.
use quod_area::unit::{self, exact, quantity};
use quod_area::{Cx, No, R};
use quod_expr::Expr;
use quod_num::Rat;

pub fn int(n: i64) -> Rat {
    Rat::from(n)
}
pub fn rule(name: &str, v: Expr) -> Expr {
    Expr::call("Rule", vec![Expr::str(name), v])
}
pub fn rat(n: Rat, u: &str) -> Expr {
    quantity(Expr::rat(n), u)
}
/// A quantity in base units: metres, newtons, pascals.
pub fn si(e: &Expr) -> Option<Rat> {
    let u = unit::of(e).filter(|u| u.pi == 0 && u.root == 1 && u.zero.is_zero())?;
    let v = &e.args_of("Quantity")?[0];
    Some(&v.as_rat().or_else(|| v.as_real().and_then(Rat::from_f64))? * &u.factor)
}
pub fn is(e: &Expr, like: &str) -> bool {
    si(e).is_some() && unit::of(e).map(|u| u.dim) == unit::unit(like).map(|u| u.dim)
}
/// The same where it has to be above 0.
pub fn over(e: &Expr, like: &str) -> bool {
    is(e, like) && si(e).is_some_and(|x| !x.is_neg() && !x.is_zero())
}
pub fn need(cx: &Cx, e: &Expr, what: &'static str) -> R<Rat> {
    match si(e) { Some(x) => Ok(x), None => cx.refuse(No::Input, what) }
}
/// So much in base units, in this unit.
pub fn per(x: &Rat, u: &str) -> Rat {
    if u.is_empty() { x.clone() } else { x * &unit::unit(u).expect("a unit of the table").factor.recip() }
}
/// So many figures that count. What needs no more than that stays as it is.
pub fn figures(x: &Rat, n: i32) -> Rat {
    if x.is_zero() { return x.clone() }
    let p = n - 1 - x.abs().to_f64().log10().floor() as i32;
    let ten = int(10).pow(p as i64);
    let half = Rat::frac(1, 2);
    let v = &x.abs() * &ten;
    let r = &Rat::from((&v + &half).floor()) * &ten.recip();
    if x.is_neg() { -&r } else { r }
}
/// A machine number to so many figures.
pub fn near(x: f64, n: i32) -> Rat {
    Rat::from_f64(x).map_or_else(Rat::zero, |x| figures(&x, n))
}
/// In the first of these units, written from large to small, in which it is not below 1.
pub fn best(x: &Rat, units: &[&str], n: i32) -> Expr {
    // Not every table of units has kip and ksi; the last one is a plain one
    let known: Vec<&str> = units.iter().copied().filter(|u| unit::unit(u).is_some()).collect();
    let u = known.iter().find(|u| per(&x.abs(), u) >= Rat::one()).or(known.last()).copied().unwrap_or("");
    rat(figures(&per(x, u), n), if x.is_zero() { known.first().copied().unwrap_or("") } else { u })
}
/// As the page writes it in a sentence: `1.25 mm`.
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
pub enum Piece {
    Num(Rat),
    Of(Expr),
    Word(String),
    /// Between two sides: 50 x 100 mm
    By,
}
/// How people write the units of this area without the shift key, and what is meant here: kn is no knot beside a beam.
const UNITS: &[(&str, &str)] = &[
    ("kn/m", "kN/m"), ("n/m", "N/m"), ("n/mm", "N/mm"), ("kg/m", "kg/m"), ("lb/ft", "lb/ft"), ("lbs/ft", "lb/ft"), ("lbf/ft", "lbf/ft"), ("lb/in", "lb/in"), ("plf", "lbf/ft"), ("klf", "kip/ft"),
    ("kn", "kN"), ("mn", "MN"), ("n", "N"), ("newton", "N"), ("newtons", "N"), ("kilonewton", "kN"), ("kilonewtons", "kN"), ("lbf", "lbf"), ("lb", "lb"), ("lbs", "lb"), ("pound", "lb"), ("pounds", "lb"), ("kip", "kip"), ("kips", "kip"),
    ("kg", "kg"), ("kilo", "kg"), ("kilos", "kg"), ("kilogram", "kg"), ("kilograms", "kg"), ("t", "t"), ("ton", "t"), ("tons", "t"), ("tonne", "t"), ("tonnes", "t"),
    ("mm", "mm"), ("cm", "cm"), ("m", "m"), ("metre", "m"), ("metres", "m"), ("meter", "m"), ("meters", "m"), ("millimetres", "mm"), ("millimeters", "mm"), ("in", "in"), ("inch", "in"), ("inches", "in"), ("\"", "in"), ("ft", "ft"), ("foot", "ft"), ("feet", "ft"), ("'", "ft"),
    ("gpa", "GPa"), ("mpa", "MPa"), ("n/mm2", "N/mm^2"), ("n/mm^2", "N/mm^2"), ("ksi", "ksi"), ("psi", "psi"),
    ("cm4", "cm^4"), ("cm^4", "cm^4"), ("mm4", "mm^4"), ("mm^4", "mm^4"), ("m^4", "m^4"), ("m4", "m^4"), ("in4", "in^4"), ("in^4", "in^4"),
];
pub fn unit_named(t: &str) -> Option<&'static str> {
    UNITS.iter().find(|u| u.0 == t).map(|u| u.1).filter(|u| unit::unit(u).is_some() || matches!(*u, "kip" | "kip/ft" | "ksi"))
}
/// A kip is a thousand pounds of force and a ksi a thousand psi; the table of units need not have them.
fn made(n: Rat, u: &str) -> Expr {
    match u { "ksi" if unit::unit(u).is_none() => rat(&n * &int(1000), "psi"), "kip" if unit::unit(u).is_none() => rat(&n * &int(1000), "lbf"), "kip/ft" if unit::unit(u).is_none() => rat(&n * &int(1000), "lbf/ft"), _ => rat(n, u) }
}
pub fn pieces(t: &str) -> Option<Vec<Piece>> {
    let t = quod_area::fold(&t.replace(['×', '✕'], " x ").replace(['Ø', 'ø', '⌀'], " diameter ").replace('²', "^2").replace('⁴', "^4").replace(['”', '“', '″'], "\"").replace(['’', '′'], "'").replace('·', "*"));
    let c: Vec<char> = t.chars().collect();
    let (mut out, mut k) = (vec![], 0);
    while k < c.len() {
        let from = k;
        if c[k].is_whitespace() || matches!(c[k], ',' | ';' | ':' | '=' | '?') { k += 1; continue }
        if c[k].is_ascii_digit() || c[k] == '.' && c.get(k + 1).is_some_and(char::is_ascii_digit) {
            while k < c.len() && (c[k].is_ascii_digit() || matches!(c[k], '.' | '/' | ',') && c.get(k + 1).is_some_and(char::is_ascii_digit)) { k += 1 }
            let mut n = exact(&c[from..k].iter().collect::<String>()).or_else(|| unit::typed(&c[from..k].iter().collect::<String>()))?.as_rat()?;
            // 1 1/2 in, 1-1/2 in
            if n.is_int() && c.get(k).is_some_and(|c| matches!(c, ' ' | '-')) {
                let mut j = k + 1;
                while j < c.len() && (c[j].is_ascii_digit() || c[j] == '/') { j += 1 }
                let f: String = c[k + 1..j].iter().collect();
                if f.contains('/') { if let Some(f) = Rat::parse(&f).filter(|f| *f < Rat::one()) { n = &n + &f; k = j } }
            }
            // The unit is the longest run behind the number that is one: "kn/m", "in"
            let mut s = k;
            while s < c.len() && matches!(c[s], ' ' | '-') { s += 1 }
            let mut e = s;
            while e < c.len() && !c[e].is_whitespace() && !matches!(c[e], ',' | ';' | ':' | '=' | '?' | '-') && !(e > s && (c[e] == '"' || c[e] == '\'')) { e += 1; if matches!(c[e - 1], '"' | '\'') { break } }
            let word: String = c[s..e].iter().collect::<String>();
            let word = word.trim_end_matches('.');
            // 40x40x3 mm: the x belongs to the next side; and "2 in the middle" has no inches
            let next: String = c[e.min(c.len())..].iter().collect::<String>().trim_start().into();
            let lone = word == "in" && ["the ", "middle", "center", "centre"].iter().any(|w| next.starts_with(w));
            if let Some(u) = unit_named(word).filter(|_| !lone) {
                k = e;
                out.push(Piece::Of(made(n, u)));
                // kn per m, kg per metre
                for per in ["per ", "/ ", "a "] {
                    let Some(r) = next.strip_prefix(per).map(|r| r.split_whitespace().next().unwrap_or("")) else { continue };
                    let Some(u2) = unit_named(r.trim_end_matches(',')).filter(|u| matches!(*u, "m" | "ft" | "mm" | "in")) else { continue };
                    if let Some(Piece::Of(q)) = out.pop() { let [v, u] = q.args() else { return None }; out.push(Piece::Of(quantity(v.clone(), &format!("{}/{u2}", u.as_str()?)))) }
                    k = c.len() - next[per.len() + r.len()..].chars().count();
                }
            } else {
                out.push(Piece::Num(n));
                // 40x3 without a space
                if c.get(k) == Some(&'x') && c.get(k + 1).is_some_and(|c| c.is_ascii_digit() || *c == ' ') { out.push(Piece::By); k += 1 }
            }
            if c.get(k) == Some(&'x') && c.get(k + 1).is_some_and(|c| c.is_ascii_digit() || *c == ' ') { out.push(Piece::By); k += 1 }
            continue;
        }
        while k < c.len() && !c[k].is_whitespace() && !matches!(c[k], ',' | ';' | ':' | '=' | '?') { k += 1 }
        let w: String = c[from..k].iter().collect::<String>().trim_end_matches('.').to_string();
        if w == "x" || w == "by" || w == "*" { out.push(Piece::By) } else if !w.is_empty() { out.push(Piece::Word(w)) }
    }
    Some(out)
}
/// Numbers beside each other with `x` between them, `50 x 100 mm`, as lengths; the last unit counts for those without.
/// What is not joined by an x stays as it is.
pub fn sides(p: &[Piece]) -> Option<(Vec<Vec<Expr>>, Vec<(usize, Piece)>)> {
    let (mut groups, mut rest, mut k) = (vec![], vec![], 0);
    while k < p.len() {
        if !matches!(p.get(k + 1), Some(Piece::By)) || !matches!(p[k], Piece::Num(_) | Piece::Of(_)) {
            if p[k] == Piece::By { return None }
            rest.push((k, p[k].clone()));
            k += 1;
            continue;
        }
        let mut g = vec![p[k].clone()];
        k += 1;
        while p.get(k) == Some(&Piece::By) {
            match p.get(k + 1) { Some(x @ (Piece::Num(_) | Piece::Of(_))) => g.push(x.clone()), _ => return None }
            k += 2;
        }
        // Without any unit nobody knows how large it is
        let mut unit = g.iter().rev().find_map(|x| match x { Piece::Of(e) => e.args()[1].as_str().map(String::from), _ => None })?;
        let mut v = vec![];
        for x in g.iter().rev() {
            match x {
                Piece::Of(e) if over(e, "m") => { unit = e.args()[1].as_str()?.into(); v.push(e.clone()) }
                Piece::Num(n) if !n.is_zero() => v.push(rat(n.clone(), &unit)),
                _ => return None,
            }
        }
        v.reverse();
        groups.push(v);
    }
    Some((groups, rest))
}
