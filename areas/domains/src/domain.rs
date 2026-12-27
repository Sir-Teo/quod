//! What a domain is: the whole numbers modulo n, a finite field, or a field of ordinary numbers; and how its elements are
//! read and written.
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;
use quod_num::{prime, Int, Rat, Ring};
use quod_poly::{convert::{to_poly, Gens}, dense::UPoly, finite::Galois};

/// `Domain["Modulo", 6]`, `Domain["Field", 3, {1, 0, 1}]`, `Domain["Numbers", "Q"]`, `Domain["Numbers", {Sqrt[2]}]`
#[derive(Clone, Debug, PartialEq)]
pub enum Dom {
    /// Modulo a number that is not prime, with its factors.
    Ring(Int, Vec<(Int, u32)>),
    Field(Galois),
    /// "Q", "R", "C"
    Numbers(char),
    /// The rationals with these numbers.
    More(Vec<Expr>),
}
pub fn text(t: impl Into<String>) -> Expr {
    Expr::str(t)
}
pub fn call(h: &str, a: Vec<Expr>) -> Expr {
    Expr::call(h, a)
}
pub fn items(e: &Expr) -> Vec<Expr> {
    (0..e.len()).filter_map(|k| e.at(k)).collect()
}
pub fn modulo(n: Int) -> Expr {
    call("Domain", vec![text("Modulo"), Expr::int(n)])
}
pub fn field(p: u64, m: &[u64]) -> Expr {
    call("Domain", vec![text("Field"), Expr::int(Int::from(p)), Expr::list(m.iter().map(|c| Expr::int(Int::from(*c))).collect())])
}
/// Of the right form; whether the polynomial is irreducible shows when it is used.
pub fn is(e: &Expr) -> bool {
    let Some(a) = e.args_of("Domain") else { return false };
    let big = |e: &Expr| e.as_int().is_some_and(|n| *n > Int::ONE);
    match (a.first().and_then(|t| t.as_str()), a) {
        // Modulo 0, or a field with 6 elements: the answer says why there is none
        (Some("Modulo" | "Field"), [_, n]) => n.as_int().is_some_and(|n| !n.is_neg()),
        (Some("Field"), [_, p, m]) => big(p) && m.is_list() && m.len() > 2 && items(m).iter().all(|c| c.as_int().is_some_and(|c| !c.is_neg())),
        (Some("Numbers"), [_, w]) => matches!(w.as_str(), Some("Q" | "R" | "C")) || w.is_list() && !w.is_empty(),
        _ => false,
    }
}
/// How people write it.
/// In a sentence: "factor x^4 + 1 modulo 5"
pub fn told(e: &Expr) -> String {
    match e.args() { [k, n] if k.as_str() == Some("Modulo") => format!("modulo {n}"), [k, ..] if k.as_str() == Some("Field") => format!("in {}", said(e)), _ => format!("over {}", said(e)) }
}
pub fn said(e: &Expr) -> String {
    let a = e.args();
    match (a.first().and_then(|t| t.as_str()), a) {
        (Some("Modulo"), [_, n]) => format!("the whole numbers modulo {n}"),
        (Some("Field"), [_, p, m]) => {
            let c: Vec<u64> = items(m).iter().filter_map(|c| c.as_int()?.to_u64()).collect();
            let q = p.as_int().and_then(|p| p.to_u64()).and_then(|p| p.checked_pow(m.len() as u32 - 1)).filter(|q| *q < 100_000);
            format!("GF({}) with {} = 0", q.map_or(format!("{p}^{}", m.len() - 1), |q| q.to_string()), spelled(&c, "a"))
        }
        (Some("Field"), [_, n]) => format!("GF({n})"),
        (Some("Numbers"), [_, w]) => match w.as_str() { Some("Q") => "the rational numbers".into(), Some("R") => "the real numbers".into(), Some("C") => "the complex numbers".into(), _ => format!("the rational numbers with {}", items(w).iter().map(Expr::to_string).collect::<Vec<_>>().join(", ")) },
        _ => e.to_string(),
    }
}
/// A polynomial as people write it, the highest power first.
pub fn spelled(c: &[u64], x: &str) -> String {
    let v: Vec<String> = c.iter().enumerate().rev().filter(|c| *c.1 != 0).map(|(k, c)| match (k, *c) {
        (0, c) => c.to_string(),
        (k, c) => format!("{}{x}{}", if c == 1 { String::new() } else { c.to_string() }, if k == 1 { String::new() } else { format!("^{k}") }),
    }).collect();
    if v.is_empty() { "0".into() } else { v.join(" + ") }
}
pub fn open(cx: &mut Cx, e: &Expr) -> R<Dom> {
    if !is(e) { return cx.refuse(No::Input, say!("{e} is no domain. IntegersModulo[7] and FiniteField[9] are", e)) }
    let a = e.args();
    match (a[0].as_str(), &a[1..]) {
        (Some("Modulo"), [n]) => {
            let n = n.as_int().cloned().unwrap_or(Int::ONE);
            cx.spend(2000)?;
            if n.is_zero() { return cx.refuse(No::Undefined, "Modulo 0 means nothing: there is no remainder after a division by 0") }
            if n == Int::ONE { return cx.refuse(No::Undefined, "Modulo 1 all whole numbers are the same, so there is nothing to work out. A modulus is a whole number from 2 on") }
            if let Some(f) = n.to_u64().and_then(Galois::prime) { return Ok(Dom::Field(f)) }
            let (f, whole) = prime::factor(&n);
            if !whole { return cx.refuse(No::Unsupported, say!("{n} is too large to be taken apart, and nothing can be said modulo a number whose factors nobody knows", n = Expr::int(n))) }
            if f.len() == 1 && f[0].1 == 1 { return cx.refuse(No::Unsupported, "A modulus can have up to 18 digits here if it is prime") }
            Ok(Dom::Ring(n, f))
        }
        (Some("Field"), [p, m]) => {
            let c: Option<Vec<u64>> = items(m).iter().map(|c| c.as_int()?.to_u64()).collect();
            let (Some(q), Some(c)) = (p.as_int().and_then(Int::to_u64), c) else { return cx.refuse(No::Unsupported, "These numbers are too large for a field here") };
            if c.len() > 65 { return cx.refuse(No::Unsupported, "Fields up to degree 64 can be worked with") }
            if Galois::prime(q).is_none() { return not_prime(cx, &Int::from(q)) }
            match Galois::new(q, &c) {
                Some(f) => Ok(Dom::Field(f)),
                None => cx.refuse(No::Input, say!("{f} can be taken apart modulo {p}, so it makes no field", f = spelled(&c, "x"), p)),
            }
        }
        (Some("Field"), [n]) => no_field(cx, n.as_int().unwrap_or(&Int::ONE)),
        (_, [w]) => Ok(match w.as_str() { Some(t) => Dom::Numbers(t.chars().next().unwrap_or('Q')), None => Dom::More(items(w)) }),
        _ => cx.refuse(No::Input, "This is no domain"),
    }
}
pub fn factors(f: &[(Int, u32)]) -> String {
    f.iter().map(|(p, e)| if *e == 1 { p.to_string() } else { format!("{p}^{e}") }).collect::<Vec<_>>().join(" · ")
}
/// A modulus that is not prime is named, with why it matters.
pub fn not_prime<T>(cx: &mut Cx, n: &Int) -> R<T> {
    let (f, _) = prime::factor(n);
    cx.refuse(No::Undefined, say!("{n} is not prime, it is {f}. Modulo {n} not every number can be divided by, so this has no clear answer there. It needs a prime such as {p}", n = Expr::int(n.clone()), f = factors(&f), p = Expr::int(prime::next_prime(n).unwrap_or(Int::from(7)))))
}
pub fn no_field<T>(cx: &mut Cx, q: &Int) -> R<T> {
    if *q <= Int::ONE { return cx.refuse(No::Undefined, "A field has at least two elements, 0 and 1") }
    let (f, whole) = prime::factor(q);
    if !whole { return cx.refuse(No::Unsupported, "This number is too large to be taken apart") }
    cx.refuse(No::Undefined, say!("There is no field with {q} elements: the number has to be a power of one prime, and {q} is {f}", q = Expr::int(q.clone()), f = factors(&f)))
}
/// A field, or the sentence that there is none.
pub fn need_field(cx: &mut Cx, e: &Expr) -> R<Galois> {
    match open(cx, e)? {
        Dom::Field(f) => Ok(f),
        Dom::Ring(n, _) => not_prime(cx, &n),
        _ => cx.refuse(No::Unsupported, say!("This works modulo a number and in finite fields, not over {d}", d = said(e))),
    }
}
/// The letters of a formula.
pub fn letters(e: &Expr) -> Vec<String> {
    fn walk(e: &Expr, v: &mut Vec<String>) {
        if let Some(s) = e.as_sym() { if !v.iter().any(|n| n == s.name()) { v.push(s.name().into()) } }
        // Packed lists hold numbers only
        e.args().iter().for_each(|x| walk(x, v));
    }
    let mut v = vec![];
    walk(e, &mut v);
    v
}
/// The letter that stands for the root in a field: `a` or a Greek letter beside a variable.
const ROOTS: &[&str] = &["a", "α", "alpha", "ω", "w", "β", "g", "θ"];
pub type P = UPoly<Galois>;

/// Formulas over a field: which letter is the variable, and which the root that makes the field.
pub struct Names {
    pub x: String,
    pub root: String,
}
/// For polynomials: with one letter it is the variable, with two one has to be a root.
pub fn names(cx: &mut Cx, f: &Galois, e: &[&Expr]) -> R<Names> {
    let mut v: Vec<String> = vec![];
    for n in e.iter().flat_map(|e| letters(e)) { if !v.contains(&n) { v.push(n) } }
    let root = |v: &[String]| ROOTS.iter().find(|r| v.iter().any(|x| x == *r)).map(|r| r.to_string());
    match &v[..] {
        [] => Ok(Names { x: "x".into(), root: "a".into() }),
        [x] => Ok(Names { x: x.clone(), root: if x == "a" { "b" } else { "a" }.into() }),
        [_, _] if f.degree() > 1 => match root(&v) {
            Some(r) => Ok(Names { x: v.iter().find(|x| **x != r).cloned().unwrap_or("x".into()), root: r }),
            None => cx.refuse(No::Input, "With two letters one has to be a, for the element that makes the field"),
        },
        _ => cx.refuse(No::Unsupported, say!("Polynomials in one letter can be worked with here, and this has {n}: {v}", n = v.len(), v = v.join(", "))),
    }
}
/// A rational number in the field. A denominator that is 0 there is refused.
pub fn number(cx: &mut Cx, f: &Galois, r: &Rat) -> R<Vec<u64>> {
    let (n, d) = (f.from_int(r.num()), f.from_int(r.den()));
    match f.div(&n, &d) {
        Some(q) => Ok(q),
        None => cx.refuse(No::Undefined, say!("{r} has no value modulo {p}: its denominator is 0 there", r = Expr::rat(r.clone()), p = Expr::int(Int::from(f.characteristic())))),
    }
}
/// The polynomial in x over the field.
pub fn poly(cx: &mut Cx, f: &Galois, e: &Expr, n: &Names) -> R<P> {
    let mut g = Gens::default();
    let (x, a) = (g.index(&Expr::sym(&n.x)), g.index(&Expr::sym(&n.root)));
    let e = without_minus(e);
    // What is divided by a number of the field is divided, by a letter not
    let Some(p) = to_poly(&e, &mut g).filter(|_| g.all().len() == 2) else { return cx.refuse(No::Input, say!("{e} is no polynomial with exact numbers", e)) };
    let mut c: Vec<Vec<u64>> = vec![];
    for (m, r) in p.terms() {
        let at = |k: usize| m.get(k).copied().unwrap_or(0) as usize;
        if at(x) > 20_000 { return cx.refuse(No::Unsupported, "The degree is too large") }
        cx.spend(50 + at(x) as u64)?;
        let r = number(cx, f, r)?;
        let root = f.pow(&f.element(&[0, 1]), &Int::from(at(a) as u64));
        if c.len() <= at(x) { c.resize(at(x) + 1, vec![]) }
        c[at(x)] = f.add(&c[at(x)], &f.mul(&r, &if at(a) == 0 { f.one() } else { root }));
    }
    Ok(UPoly::new(f.clone(), c))
}
fn without_minus(e: &Expr) -> Expr {
    e.rebuild(&|_| false, &mut |t| match (t.args_of("Subtract"), t.args_of("Minus"), t.args_of("Divide")) {
        (Some([a, b]), ..) => call("Plus", vec![a.clone(), call("Times", vec![Expr::from(-1), b.clone()])]),
        (_, Some([a]), _) => call("Times", vec![Expr::from(-1), a.clone()]),
        (_, _, Some([a, b])) if b.as_rat().is_some_and(|r| !r.is_zero()) => call("Times", vec![Expr::rat(b.as_rat().unwrap_or(Rat::one()).recip()), a.clone()]),
        _ => t,
    })
}
/// An element of the field. Its letter, whichever it is, is the one that makes the field; powers and quotients may stand in it.
pub fn element(cx: &mut Cx, f: &Galois, e: &Expr, root: &str) -> R<Vec<u64>> {
    if let Some(r) = e.as_rat() { return number(cx, f, &r) }
    if e.as_sym().is_some() {
        return if f.degree() > 1 && e.is_sym(root) { Ok(f.element(&[0, 1])) } else { cx.refuse(No::Input, say!("{e} is no element of {d}", e, d = field_said(f))) };
    }
    if let Some([v, d]) = e.args_of("InDomain") {
        let own = need_field(cx, d)?;
        return if own == *f { element(cx, f, v, "a") } else { cx.refuse(No::Input, "These are elements of two different domains, and they cannot be mixed") };
    }
    cx.spend(100 * f.degree() as u64 * f.degree() as u64)?;
    let a = e.args();
    match (e.head_name(), a) {
        (Some("Plus" | "Times"), _) if !a.is_empty() => {
            let plus = e.head_name() == Some("Plus");
            let mut out = if plus { f.zero() } else { f.one() };
            for x in a { let x = element(cx, f, x, root)?; out = if plus { f.add(&out, &x) } else { f.mul(&out, &x) } }
            Ok(out)
        }
        (Some("Subtract"), [a, b]) => { let (a, b) = (element(cx, f, a, root)?, element(cx, f, b, root)?); Ok(f.sub(&a, &b)) }
        (Some("Minus"), [a]) => element(cx, f, a, root).map(|a| f.neg(&a)),
        (Some("Divide"), [a, b]) => { let (a, b) = (element(cx, f, a, root)?, element(cx, f, b, root)?); divide(cx, f, &a, &b) }
        (Some("Power"), [b, n]) if n.as_int().is_some() => {
            let (b, n) = (element(cx, f, b, root)?, n.as_int().cloned().unwrap_or(Int::ONE));
            cx.spend(n.bits() as u64 * 50 * (f.degree() * f.degree()) as u64)?;
            let v = f.pow(&b, &n.abs());
            if n.is_neg() { divide(cx, f, &f.one(), &v) } else { Ok(v) }
        }
        _ => cx.refuse(No::Input, say!("{e} is no element of {d}", e, d = field_said(f))),
    }
}
pub fn divide(cx: &mut Cx, f: &Galois, a: &Vec<u64>, b: &Vec<u64>) -> R<Vec<u64>> {
    match f.div(a, b) { Some(q) => Ok(q), None => cx.refuse(No::Undefined, "This would divide by 0") }
}
pub fn field_said(f: &Galois) -> String {
    if f.degree() == 1 { format!("the whole numbers modulo {}", f.characteristic()) } else { format!("GF({}^{}) with {} = 0", f.characteristic(), f.degree(), spelled(f.modulus(), "a")) }
}
/// Which letter an element has: the only one in it, or a.
pub fn root_of(e: &[&Expr]) -> String {
    let mut v: Vec<String> = e.iter().flat_map(|e| letters(e)).collect();
    v.dedup();
    if v.len() == 1 { v.remove(0) } else { "a".into() }
}
/// An element as an expression in the letter of the root, the highest power first as people write it.
pub fn write(c: &[u64], root: &str) -> Expr {
    sum(c.iter().enumerate().filter(|c| *c.1 != 0).map(|(k, c)| term(Expr::int(Int::from(*c)), root, k)).collect())
}
fn term(c: Expr, x: &str, k: usize) -> Expr {
    let p = match k { 0 => return c, 1 => Expr::sym(x), k => call("Power", vec![Expr::sym(x), Expr::from(k as i64)]) };
    if c.is_int(1) { p } else { call("Times", vec![c, p]) }
}
fn sum(mut t: Vec<Expr>) -> Expr {
    match t.len() { 0 => Expr::from(0), 1 => t.remove(0), _ => call("Plus", t) }
}
pub fn write_poly(p: &P, n: &Names) -> Expr {
    sum(p.coeffs().iter().enumerate().filter(|c| !c.1.is_empty()).map(|(k, c)| term(write(c, &n.root), &n.x, k)).collect())
}
