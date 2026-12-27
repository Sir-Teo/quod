//! Domains and questions about them in the words of people: "mod 7", "GF(9)", "3x = 4 mod 6".
use crate::domain::{self, call, field, letters, modulo, text};
use crate::tables::of_size;
use quod_expr::Expr;
use quod_num::Int;
use quod_poly::convert::{to_poly, Gens};

fn lead<'a>(t: &'a str, by: &[&str]) -> Option<&'a str> {
    by.iter().find(|w| t.len() >= w.len() && t.is_char_boundary(w.len()) && t[..w.len()].eq_ignore_ascii_case(w)).map(|w| &t[w.len()..])
}
/// `x = 2 mod 3, x = 3 mod 5`: the remainders and the moduli
pub fn remainders(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches(['?', '.']).replace('≡', "=").replace(['(', ')'], " ").replace(", and ", ",").replace(" and ", ",");
    let mut letter = "";
    let (mut r, mut m) = (vec![], vec![]);
    for p in t.split([',', ';']).filter(|p| !p.trim().is_empty()) {
        let (x, rest) = p.split_once('=')?;
        let (a, n) = rest.split_once("mod")?;
        let x = x.trim();
        if x.len() != 1 || !x.bytes().all(|b| b.is_ascii_lowercase()) || !letter.is_empty() && letter != x { return None }
        letter = x;
        r.push(Expr::int(Int::parse(a.trim())?));
        m.push(Expr::int(Int::parse(n.trim_start_matches("ulo").trim()).filter(|n| *n > Int::ZERO)?));
    }
    (r.len() > 1).then(|| Expr::list(vec![Expr::list(r), Expr::list(m)]))
}
pub fn are_remainders(e: &Expr) -> bool {
    e.is_list() && e.len() == 2 && e.at(0).zip(e.at(1)).is_some_and(|(r, m)| r.is_list() && m.is_list() && r.len() == m.len() && r.len() > 1)
}
pub fn said_remainders(e: &Expr) -> String {
    let Some((r, m)) = e.at(0).zip(e.at(1)) else { return e.to_string() };
    (0..r.len()).filter_map(|k| Some(format!("x = {} mod {}", r.at(k)?, m.at(k)?))).collect::<Vec<_>>().join(", ")
}
fn numbers(what: Expr) -> Expr {
    call("Domain", vec![text("Numbers"), what])
}
/// Formulas as people type them: `2x^2 + 1`, `x²`, `√2`
pub fn formula(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches([',', '.', '?']).replace('²', "^2").replace('³', "^3").replace('⁴', "^4").replace('−', "-").replace('·', "*").replace('×', "*");
    if t.is_empty() || t.len() > 400 || t.contains(['=', '<', '>', '"', ';', '{', '&', '|', '!', '[', '%', ',', ':']) { return None }
    // Only letters that stand alone: "class" is no product of five
    if t.split(|c: char| !c.is_alphabetic()).any(|w| w.chars().count() > 1 && !matches!(w, "alpha" | "sqrt")) { return None }
    let e = quod_expr::parse(&t.replace("sqrt", "Sqrt").replace("Sqrt(", "Sqrt[(")).ok().or_else(|| quod_expr::parse(&t).ok())?;
    let e = rebuilt(&e);
    let fine = !e.any(&mut |x| x.head_name().is_some_and(|h| !matches!(h, "Plus" | "Times" | "Power" | "Sqrt")));
    fine.then_some(e)
}
fn rebuilt(e: &Expr) -> Expr {
    let minus = |b: &Expr| call("Times", vec![Expr::from(-1), b.clone()]);
    e.rebuild(&|_| false, &mut |t| match (t.head_name(), t.args()) {
        (Some("Subtract"), [a, b]) => call("Plus", vec![a.clone(), minus(b)]),
        (Some("Minus"), [a]) => match a.as_rat() { Some(r) => Expr::rat(-&r), None => minus(a) },
        (Some("Divide"), [a, b]) => match (a.as_int(), b.as_int()) { (Some(p), Some(q)) if !q.is_zero() => Expr::rat(quod_num::Rat::new(p.clone(), q.clone())), _ => call("Times", vec![a.clone(), call("Power", vec![b.clone(), Expr::from(-1)])]) },
        _ => t,
    })
}
/// The coefficients of a polynomial in one letter modulo p, the lowest first.
fn coefficients(t: &str, p: u64) -> Option<Vec<u64>> {
    let e = formula(t)?;
    let mut g = Gens::default();
    let f = to_poly(&e, &mut g).filter(|_| g.all().len() == 1)?;
    let mut c = vec![];
    for (m, r) in f.terms() {
        let k = m.first().copied().unwrap_or(0) as usize;
        if k > 64 || !r.is_int() { return None }
        if c.len() <= k { c.resize(k + 1, 0) }
        c[k] = r.num().div_floor(&Int::from(p)).1.to_u64()?;
    }
    (c.len() > 2).then_some(c)
}
/// `9`, `3^2`, `2^8`
fn size(t: &str) -> Option<(u64, u64)> {
    let t = t.trim();
    if let Some((p, k)) = t.split_once('^') {
        let (p, k): (u64, u64) = (p.trim().parse().ok()?, k.trim_matches(['{', '}', ' ']).parse().ok()?);
        return (p > 1 && k > 0 && k <= 64).then_some((p, k));
    }
    if let Some((p, k)) = t.split_once(',') { return Some((p.trim().parse().ok()?, k.trim().parse().ok().filter(|k| (1..=64).contains(k))?)) }
    t.parse().ok().map(|q| (q, 1))
}
/// The field with p^k elements, or by a polynomial. A number that is no power of a prime is kept as it is: the answer says why.
fn galois(q: (u64, u64), m: Option<&str>) -> Option<Expr> {
    let prime = |p: u64| quod_num::prime::is_prime(&Int::from(p)) == Some(true);
    if let Some(m) = m.map(str::trim).filter(|m| !m.is_empty() && q.0 > 1) {
        let p = if prime(q.0) { q.0 } else { quod_num::prime::factor(&Int::from(q.0)).0.first()?.0.to_u64()? };
        return Some(field(p, &coefficients(m, p)?));
    }
    let sized = |q: u64| of_size(q).unwrap_or_else(|| call("Domain", vec![text("Field"), Expr::int(Int::from(q))]));
    if q.1 == 1 { return Some(if q.0 < 2 { call("Domain", vec![text("Field"), Expr::int(Int::from(q.0))]) } else { sized(q.0) }) }
    if !prime(q.0) { return Some(sized(q.0.checked_pow(q.1 as u32)?)) }
    Some(field(q.0, quod_poly::finite::Galois::first(q.0, q.1 as usize)?.modulus()))
}
/// `mod 7`, `modulo 7`, `Z/7Z`, `Z_7`, `GF(9)`, `F_9`, `GF(2^8) with x^8+x^4+x^3+x+1`, `over Q`, `Q(sqrt 2)`
pub fn domain(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches(['?', '.']).trim();
    if let Some(inner) = t.strip_prefix('(').and_then(|t| t.strip_suffix(')')).filter(|t| lead(t, &["mod"]).is_some()) { return domain(inner) }
    let whole = |t: &str| Int::parse(t.trim()).filter(|n| *n > Int::ZERO);
    if let Some(r) = lead(t, &["modulo ", "mod ", "mod", "modulus ", "with modulus ", "in arithmetic modulo ", "in mod "]) { return Some(modulo(Int::parse(r.trim()).filter(|n| !n.is_neg())?)) }
    let named = lead(t, &["over the ", "over ", "in the ", "in ", "on "]);
    let r = named.unwrap_or(t);
    let r = lead(r, &["the field ", "field ", "the ring of ", "ring of ", "the ring ", "ring ", "galois field ", "finite field ", "the finite field ", "the galois field "]).unwrap_or(r).trim();
    if let Some(r) = lead(r, &["the integers modulo ", "integers modulo ", "the integers mod ", "integers mod ", "whole numbers modulo ", "residues modulo ", "arithmetic modulo ", "modulo ", "mod "]) { return Some(modulo(whole(r)?)) }
    if let Some(r) = lead(r, &["with ", "of size ", "of order "]).filter(|_| t.to_lowercase().contains("field")) { return galois(size(r.trim_end_matches(" elements"))?, None) }
    // Z/7Z, Z/7, Z_7, ℤ/7ℤ
    if let Some(r) = r.strip_prefix(['Z', 'ℤ']).and_then(|r| r.strip_prefix(['/', '_'])) {
        let r = r.trim_matches(['(', ')', '{', '}', ' ']).trim_end_matches(['Z', 'ℤ']);
        return Some(modulo(whole(r)?));
    }
    let gf = lead(r, &["GF"]).or_else(|| r.strip_prefix(['F', '𝔽']).filter(|r| r.starts_with(['_', '(', '{']) || r.starts_with(|c: char| c.is_ascii_digit()) && named.is_some()));
    if let Some(r) = gf {
        let r = r.trim_start_matches('_').trim();
        // The size in brackets, or up to a space or a [
        let (q, rest) = match r.strip_prefix(['(', '{']) { Some(r) => { let k = r.find([')', '}'])?; (&r[..k], &r[k + 1..]) } None => { let k = r.find(|c: char| !c.is_ascii_digit() && c != '^').unwrap_or(r.len()); (&r[..k], &r[k..]) } };
        let rest = rest.trim();
        if rest.is_empty() { return galois(size(q)?, None) }
        let m = match rest.strip_prefix('[') { Some(r) => r.split_once(']')?.1.trim().strip_prefix('/')?, None => lead(rest, &["with ", "modulo ", "mod ", "by ", "using "])? };
        let m = m.trim().trim_end_matches("= 0").trim_end_matches("=0").trim();
        return galois(size(q)?, Some(m.strip_prefix('(').and_then(|m| m.strip_suffix(')')).unwrap_or(m)));
    }
    // Q(sqrt 2), Q(i)
    if let Some(inner) = r.strip_prefix(['Q', 'ℚ']).and_then(|r| r.trim().strip_prefix('(')).and_then(|r| r.strip_suffix(')')) {
        return inner.split(',').map(root).collect::<Option<Vec<_>>>().map(|v| numbers(Expr::list(v)));
    }
    if named.is_none() && !matches!(r, "ℚ" | "ℝ" | "ℂ") { return None }
    Some(numbers(text(match r.trim_end_matches(" numbers").trim_end_matches(" number") { "Q" | "ℚ" | "Z" | "ℤ" | "rationals" | "rational" | "integers" => "Q", "R" | "ℝ" | "reals" | "real" => "R", "C" | "ℂ" | "complex" | "complexes" => "C", _ => return None })))
}
fn root(t: &str) -> Option<Expr> {
    let t = t.trim();
    if t == "i" { return Some(Expr::sym("I")) }
    let n = lead(t, &["sqrt", "√"])?.trim().trim_matches(['(', ')']).trim().parse::<i64>().ok()?;
    Some(call("Sqrt", vec![Expr::from(n)]))
}
/// What `formula` gives, with a letter in it: numbers alone are for others.
pub fn polynomial(t: &str) -> Option<Expr> {
    formula(t).filter(|e| !letters(e).is_empty())
}
pub fn is_polynomial(e: &Expr) -> bool {
    e.is_sym("a") || !letters(e).is_empty() && !e.any(&mut |x| x.head_name().is_some_and(|h| !matches!(h, "Plus" | "Times" | "Power" | "Sqrt" | "Complex")) || x.as_str().is_some()) || e.as_rat().is_some()
}
pub fn galois_field(t: &str) -> Option<Expr> {
    domain(t).filter(is_galois)
}
pub fn is_galois(e: &Expr) -> bool {
    domain::is(e) && e.args()[0].as_str() == Some("Field")
}
/// Where the domain begins: "x^2 = 2 (mod 7)" is an equation and "(mod 7)".
fn cut(t: &str) -> Option<(&str, Expr)> {
    let low = t.to_ascii_lowercase();
    let at = ["(mod", " mod ", ", mod ", " modulo ", " in gf", " over gf", " in f_", " over f_", " in z_", " over z_", " in z/", " over z/", " in the integers mod", " in the field", " in the rational", " in the real", " in the complex", " in q", " over q"].iter().filter_map(|w| low.rfind(w)).min()?;
    Some((t[..at].trim().trim_end_matches([',', '(']).trim(), domain(t[at..].trim_start_matches([',', ' ']))?))
}
const VERBS: &[&str] = &["solve the congruence ", "solve the equation ", "solve the system of equations ", "solve the system of congruences ", "solve the system ", "solve for x: ", "solve for x ", "solve ", "find x such that ", "find x if ", "x with ", "x such that ", "all x with ", "all x such that ", "find all x such that ", "find all x with ", "find x with ", "find x: ", "what is x if ", "what are the solutions of ", "solutions of ", "solution of ", "for which x is ", "find all solutions of ", "find all solutions to ", "all solutions of ", "find the solutions of ", "such that ", "with ", "x if ", "x is ", "x: "];
/// `3x = 4 mod 6`, `x^2 ≡ 2 (mod 7)`, `x + y = 3, x - y = 1 mod 5`
pub fn congruence(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches(['?', '.']);
    // One modulus for all: "x = 2 mod 3, x = 3 mod 5" asks for something else
    if t.to_lowercase().matches("mod").count() > 1 { return None }
    let (left, d) = cut(t)?;
    let left = lead(left, VERBS).unwrap_or(left);
    let v = left.replace("≡", "=").replace("==", "=").replace(" and ", ",").replace(';', ",");
    let eqs: Vec<Expr> = v.split(',').map(|p| { let (a, b) = p.split_once('=')?; Some(call("Equal", vec![formula(a)?, formula(b)?])) }).collect::<Option<_>>()?;
    let mut x: Vec<String> = eqs.iter().flat_map(letters).collect();
    x.sort();
    x.dedup();
    // "5 = 12 mod 7" is a statement, and "a = 3 mod 7" gives a its value
    if x.is_empty() || x.len() > 6 || x.len() == 1 && eqs.len() == 1 && eqs[0].args()[0].as_sym().is_some() && eqs[0].args()[1].as_rat().is_some_and(|r| r.is_int()) && !t.contains('≡') && lead(t, VERBS).is_none() { return None }
    let sym = |x: &String| Expr::sym(x);
    Some(match (&eqs[..], &x[..]) {
        ([e], [x]) => call("Solve", vec![e.clone(), sym(x), d]),
        _ => call("Solve", vec![Expr::list(eqs.clone()), Expr::list(x.iter().map(sym).collect()), d]),
    })
}
pub fn is_congruence(e: &Expr) -> bool {
    e.args_of("Solve").is_some_and(|a| a.len() == 3 && domain::is(&a[2]))
}
/// `(x+1)(x^2+1) in GF(8)`, `x^10 + x mod 3`
pub fn reduced(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches(['?', '.']);
    let (e, d) = cut(t)?;
    if e.contains("{{") { return product(e, d) }
    // "1/3 mod 7" asks for what gives 1 with 3
    if let Some((p, q)) = e.split_once('/').and_then(|(p, q)| Some((Int::parse(p.trim())?, Int::parse(q.trim())?))).filter(|x| !x.1.is_zero() && !is_galois(&d)) {
        let r = quod_num::Rat::new(p, q);
        return (!r.is_int()).then(|| call("ValueIn", vec![Expr::rat(r), d]));
    }
    let e = formula(lead(e, &["what is ", "calculate ", "compute ", "work out ", "reduce ", "simplify ", "expand ", "evaluate "]).unwrap_or(e))?;
    let n = letters(&e).len();
    // Numbers modulo a number are arithmetic, and "x mod 7" is a formula
    match is_galois(&d) { true if n < 2 && !e.is_atom() => Some(call("ValueIn", vec![e, d])), false if (n == 1 || n > 1 && d.args()[0].as_str() == Some("Modulo")) && e.any(&mut |x| x.args_of("Power").is_some_and(|a| a[1].as_i64().is_some_and(|k| k > 1))) => Some(call("Expand", vec![e, d])), _ => None }
}
/// `{{1, 2}, {3, 4}} * {{2, 0}, {1, 1}}`: rows times columns, and not entry by entry
fn product(t: &str, d: Expr) -> Option<Expr> {
    let v = t.split(['*', '·', '×', '.']).map(|m| quod_expr::parse(m.trim()).ok().filter(|m| domain::items(m).iter().all(Expr::is_list) && m.is_list())).collect::<Option<Vec<_>>>()?;
    let [a, b] = <[Expr; 2]>::try_from(v).ok()?;
    Some(call("Dot", vec![a, b, d]))
}
pub fn said(e: &Expr) -> String {
    if let Some([a, b, d]) = e.args_of("Dot") { return format!("the matrix product {a} times {b} {}", domain::told(d)) }
    match e.args() {
        [q, _, d] => { let one = |q: &Expr| q.args_of("Equal").map_or(q.to_string(), |a| format!("{} = {}", a[0], a[1])); format!("solve {} {}", if q.is_list() { q.args().iter().map(one).collect::<Vec<_>>().join(", ") } else { one(q) }, domain::told(d)) }
        [f, d] => format!("{f} {}", domain::told(d)),
        _ => e.to_string(),
    }
}
/// A domain that stands alone; "over Q" is no question.
pub fn alone(t: &str) -> Option<Expr> {
    domain(t).filter(|d| !d.args()[1].is_list() && d.args()[0].as_str() != Some("Numbers")).map(|d| call("DomainFacts", vec![d]))
}
pub fn is_reduced(e: &Expr) -> bool {
    e.args_of("ValueIn").is_some() || e.args_of("Dot").is_some_and(|a| a.len() == 3 && domain::is(&a[2])) || e.args_of("Expand").is_some_and(|a| a.len() == 2 && domain::is(&a[1]))
}
/// A number built of roots: `sqrt 2 + sqrt 3`, `1 + i`, `(1 + sqrt 5)/2`
pub fn surd(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches(['?', '.']);
    // sqrt 2 and √2 get their brackets, cbrt(2) and i their names
    let mut s = String::new();
    let mut r = &t.replace('√', "sqrt ")[..];
    while let Some(c) = r.chars().next() {
        if let Some((k, by)) = [("sqrt", "1/2"), ("cbrt", "1/3"), ("cube root of", "1/3"), ("square root of", "1/2")].iter().find(|w| r.starts_with(w.0)) {
            let inner = r[k.len()..].trim_start();
            let (body, rest) = if inner.starts_with('(') {
                let mut depth = 0;
                let end = inner.char_indices().find(|(_, c)| { depth += (*c == '(') as i32 - (*c == ')') as i32; depth == 0 })?.0 + 1;
                inner.split_at(end)
            } else {
                inner.split_at(inner.find(|c: char| !c.is_ascii_digit()).unwrap_or(inner.len()))
            };
            if body.is_empty() { return None }
            let inside = if body.starts_with('(') { surd_text(&body[1..body.len() - 1])? } else { body.into() };
            s += &format!("(({inside})^({by}))");
            r = rest;
        } else {
            s.push(c);
            r = &r[c.len_utf8()..];
        }
    }
    let e = quod_expr::parse(&s.replace('i', "I")).ok().map(|e| rebuilt(&e))?;
    // A plain number is read by others; one that a root turns out to be, as in Sqrt[4], has its polynomial all the same
    (is_surd(&e) && e.as_rat().is_none()).then_some(e)
}
fn surd_text(t: &str) -> Option<String> {
    if t.contains(['s', 'c', '√']) { return surd(t).map(|e| e.to_string()) }
    Some(t.into())
}
pub fn is_surd(e: &Expr) -> bool {
    fn built(e: &Expr) -> bool {
        e.as_rat().is_some() || e.is_sym("I") || matches!(e.head_name(), Some("Plus" | "Times" | "Power" | "Sqrt" | "Complex")) && !e.args().is_empty() && e.args().iter().all(built)
    }
    built(e)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn said(e: Option<Expr>) -> String { e.map_or("-".into(), |e| e.to_string()) }
    #[test]
    fn domains() {
        for (t, a) in [
            ("mod 7", "Domain[\"Modulo\", 7]"), ("modulo 6", "Domain[\"Modulo\", 6]"), ("(mod 7)", "Domain[\"Modulo\", 7]"), ("Z/7Z", "Domain[\"Modulo\", 7]"), ("in Z_12", "Domain[\"Modulo\", 12]"), ("GF(7)", "Domain[\"Modulo\", 7]"),
            ("GF(9)", "Domain[\"Field\", 3, {1, 0, 1}]"), ("over F_9", "Domain[\"Field\", 3, {1, 0, 1}]"), ("GF(2^3)", "Domain[\"Field\", 2, {1, 1, 0, 1}]"), ("GF(8) with x^3+x^2+1", "Domain[\"Field\", 2, {1, 0, 1, 1}]"), ("F_2[x]/(x^3+x^2+1)", "Domain[\"Field\", 2, {1, 0, 1, 1}]"),
            ("Z/1", "Domain[\"Modulo\", 1]"), ("the field with 9 elements", "Domain[\"Field\", 3, {1, 0, 1}]"), ("over the rationals", "Domain[\"Numbers\", \"Q\"]"), ("over Q", "Domain[\"Numbers\", \"Q\"]"), ("Q(sqrt 2)", "Domain[\"Numbers\", {Sqrt[2]}]"), ("over the real numbers", "Domain[\"Numbers\", \"R\"]"),
            ("Q", "-"), ("C", "-"), ("GF(6)", "Domain[\"Field\", 6]"), ("mod x", "-"), ("France", "-"), ("F16", "-"), ("modern", "-"), ("field of wheat", "-"),
        ] { assert_eq!(said(domain(t)), a, "{t}") }
    }
    #[test]
    fn questions() {
        for (t, a) in [
            ("3x = 4 mod 6", "Solve[3*x == 4, x, Domain[\"Modulo\", 6]]"), ("solve x^2 ≡ 2 (mod 7)", "Solve[x^2 == 2, x, Domain[\"Modulo\", 7]]"), ("x + y = 3, x - y = 1 mod 5", "Solve[{x + y == 3, x + -1*y == 1}, {x, y}, Domain[\"Modulo\", 5]]"), ("x^2 = 2 in Q(sqrt 2)", "Solve[x^2 == 2, x, Domain[\"Numbers\", {Sqrt[2]}]]"), ("x = 2 mod 3, x = 3 mod 5", "-"), ("x = 3 mod 7", "-"), ("5 = 12 mod 7", "-"),
        ] { assert_eq!(said(congruence(t)).replace("3 x", "3*x").replace("x - y", "x + -1*y"), a, "{t}") }
        assert_eq!(said(reduced("(x+1)(x^2+1) in GF(8)")), "ValueIn[(x + 1)*(x^2 + 1), Domain[\"Field\", 2, {1, 1, 0, 1}]]");
        assert_eq!(said(reduced("x mod 7")), "-");
        assert_eq!(said(reduced("5 mod 7")), "-");
        assert_eq!(said(reduced("3.5 mod 2")), "-");
        assert_eq!(said(reduced("1/3 mod 7")), "ValueIn[1/3, Domain[\"Modulo\", 7]]");
        assert_eq!(said(reduced("{{1,2},{3,4}} * {{2,0},{1,1}} mod 5")), "{{1, 2}, {3, 4}} . {{2, 0}, {1, 1}} . Domain[\"Modulo\", 5]");
        for t in ["sqrt 2 + sqrt 3", "(1 + sqrt(5))/2", "1 + i", "sqrt(2 + sqrt 3)", "cbrt(2)"] { assert!(surd(t).is_some(), "{t}") }
        for t in ["3", "x", "sin(1)", "apples"] { assert!(surd(t).is_none(), "{t}") }
    }
}
