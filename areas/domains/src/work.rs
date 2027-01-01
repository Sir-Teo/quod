//! Elements, polynomials and equations over a domain.
use crate::domain::{self, call, element, field_said, items, names, need_field, not_prime, open, poly, root_of, said, text, write, write_poly, Dom, Names, P};
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::{prime, Int, Rat, Ring};
use quod_poly::{convert::{from_poly, to_poly, Gens}, dense::UPoly, factor_full, finite, finite::Galois, Poly};

pub fn done(e: Expr) -> R {
    Ok(Out::Done(e))
}
pub fn findings(name: &str, a: &[Expr], says: String, rest: Vec<(&str, Expr)>) -> R {
    let rule = |k: &str, v: Expr| call("Rule", vec![text(k), v]);
    let v = [("Says", text(says))].into_iter().chain(rest).map(|(k, v)| rule(k, v)).collect();
    done(call("Findings", vec![call("Hold", vec![call(name, a.to_vec())]), Expr::list(v)]))
}
pub fn long<T>(cx: &mut Cx) -> R<T> {
    cx.refuse(No::Unsupported, "This takes more work than one question is given here")
}
pub fn int(n: Int) -> Expr {
    Expr::int(n)
}
fn big(n: u64) -> Expr {
    Expr::int(Int::from(n))
}
/// What the letter of an extension stands for, said where it is seen.
fn explain(cx: &mut Cx, f: &Galois, root: &str, out: &Expr) {
    if f.degree() > 1 && domain::letters(out).iter().any(|l| l == root) {
        cx.note(say!("{root} is the element that makes the field: {m} = 0", root = root.to_string(), m = domain::spelled(f.modulus(), root)));
    }
}

// ---------- making domains ----------
pub fn integers_modulo(cx: &mut Cx, a: &[Expr]) -> R {
    match a[0].as_int().filter(|n| **n > Int::ONE) { Some(n) => done(domain::modulo(n.clone())), None => cx.refuse(No::Input, "A modulus is a whole number from 2 on") }
}
pub fn finite_field(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(q) = a[0].as_int().filter(|n| **n > Int::ONE).cloned() else { return cx.refuse(No::Input, "A finite field has 2 or more elements") };
    cx.spend(20_000)?;
    let (f, whole) = prime::factor(&q);
    if !whole { return cx.refuse(No::Unsupported, "This number is too large to be taken apart") }
    // FiniteField[2, 8], FiniteField[256], FiniteField[2, x^8 + x^4 + x^3 + x + 1]
    let (p, k) = match (&f[..], a[1].as_i64()) {
        ([(p, e)], None | Some(0)) => (p.clone(), *e as usize),
        ([(p, 1)], Some(k)) if k > 0 => (p.clone(), k as usize),
        ([_], _) => return cx.refuse(No::Input, "Write FiniteField[9] or FiniteField[3, 2]"),
        _ => return domain::no_field(cx, &q),
    };
    let Some(p) = p.to_u64().filter(|p| Galois::prime(*p).is_some()) else { return cx.refuse(No::Unsupported, "Primes up to 18 digits can be worked with here") };
    if a[1].as_i64().is_none() {
        // A polynomial in its own letter
        let base = Galois::prime(p).unwrap_or_else(|| unreachable!("a prime"));
        let n = names(cx, &base, &[&a[1]])?;
        let f = poly(cx, &base, &a[1], &n)?;
        if f.degree().is_none_or(|d| d < 2) { return cx.refuse(No::Input, "The polynomial needs degree 2 or more") }
        let c: Vec<u64> = f.coeffs().iter().map(|c| c.first().copied().unwrap_or(0)).collect();
        // Whether it makes a field
        let d = domain::field(p, &c);
        if a[0].as_int() != Some(&Int::from(p)) && Int::from(p).pow(f.degree().unwrap_or(0) as u64) != a[0].as_int().cloned().unwrap_or(Int::ONE) { return cx.refuse(No::Input, say!("A polynomial of degree {d} makes a field with {p}^{d} elements, not {q}", d = f.degree().unwrap_or(0), p = big(p), q = a[0])) }
        return open(cx, &d).and_then(|x| match x { Dom::Field(f) => done(domain::field(p, f.modulus())), _ => done(d) });
    }
    if k == 1 { return done(domain::modulo(Int::from(p))) }
    if k > 64 { return cx.refuse(No::Unsupported, "Fields up to degree 64 can be worked with") }
    cx.spend(200_000 * k as u64)?;
    match Galois::first(p, k) {
        Some(f) => {
            cx.note(say!("There is one field of this size; its elements are written with a root of the first irreducible polynomial, {m}", m = domain::spelled(f.modulus(), "x")));
            done(domain::field(p, f.modulus()))
        }
        None => long(cx),
    }
}
/// What stands behind `Over`, `Modulus` and `Extension`.
pub fn domain_of(cx: &mut Cx, a: &[Expr]) -> R {
    let (how, v) = (a[0].as_str().unwrap_or(""), &a[1]);
    if domain::is(v) { return done(v.clone()) }
    if v.as_int().is_some() { return integers_modulo(cx, &a[1..]) }
    let numbers = |t: &str| done(call("Domain", vec![text("Numbers"), text(t)]));
    match (how, v.as_sym().map(|s| s.name())) {
        ("Over", Some("Rationals" | "Integers")) => numbers("Q"),
        ("Over", Some("Reals")) => numbers("R"),
        ("Over", Some("Complexes")) => numbers("C"),
        ("Extension", _) => done(call("Domain", vec![text("Numbers"), if v.is_list() { v.clone() } else { Expr::list(vec![v.clone()]) }])),
        ("Modulus", _) => cx.refuse(No::Input, say!("A modulus is a whole number from 2 on, not {v}", v)),
        _ => cx.refuse(No::Input, say!("{v} is no domain. IntegersModulo[7], FiniteField[9], Rationals, Reals and Complexes are", v)),
    }
}

// ---------- elements with their domain ----------
fn element_in(cx: &mut Cx, v: &Expr, d: &Expr) -> R<Expr> {
    match open(cx, d)? {
        Dom::Field(f) => { let root = root_of(&[v]); let e = element(cx, &f, v, &root)?; Ok(call("InDomain", vec![write(&e, "a"), d.clone()])) }
        Dom::Ring(n, _) => Ok(call("InDomain", vec![int(residue(cx, v, &n)?), d.clone()])),
        _ => cx.refuse(No::Unsupported, "Ordinary numbers need no domain: write them as they are"),
    }
}
pub fn in_domain(cx: &mut Cx, a: &[Expr]) -> R {
    let e = element_in(cx, &a[0], &a[1])?;
    if e.args() == a { Ok(Out::Same) } else { done(e) }
}
pub fn is_element(e: &Expr) -> bool {
    matches!(e.args_of("InDomain"), Some([_, d]) if domain::is(d))
}
pub fn element_said(e: &Expr) -> String {
    match e.args_of("InDomain") { Some([v, d]) => match d.args() { [t, n] if t.as_str() == Some("Modulo") => format!("{v} (mod {n})"), _ => format!("{v} in {}", said(d)) }, _ => e.to_string() }
}
fn both(cx: &mut Cx, a: &[Expr], h: &str) -> R {
    let parts = |e: &Expr| e.args_of("InDomain").map(|a| (a[0].clone(), Some(a[1].clone()))).unwrap_or((e.clone(), None));
    let ((x, d), (y, c)) = (parts(&a[0]), parts(&a[1]));
    let d = match (d, c) {
        (Some(d), Some(c)) if d != c => return cx.refuse(No::Input, say!("These are elements of two different domains, {d} and {c}, and they cannot be mixed", d = said(&d), c = said(&c))),
        (Some(d), _) | (_, Some(d)) => d,
        _ => return Ok(Out::Same),
    };
    element_in(cx, &call(h, vec![x, y]), &d).map(Out::Done)
}
pub fn plus(cx: &mut Cx, a: &[Expr]) -> R { both(cx, a, "Plus") }
pub fn times(cx: &mut Cx, a: &[Expr]) -> R { both(cx, a, "Times") }
pub fn power(cx: &mut Cx, a: &[Expr]) -> R { both(cx, a, "Power") }

/// A formula of whole numbers and quotients modulo n, whatever n is.
pub fn residue(cx: &mut Cx, e: &Expr, n: &Int) -> R<Int> {
    let m = |x: Int| x.div_floor(n).1;
    if let Some(r) = e.as_rat() { return inverse_of(cx, r.den(), n).map(|d| m(r.num() * &d)) }
    if let Some([v, d]) = e.args_of("InDomain") {
        return if *d == domain::modulo(n.clone()) { residue(cx, v, n) } else { cx.refuse(No::Input, "These are elements of two different domains, and they cannot be mixed") };
    }
    cx.spend(50 + n.bits() as u64)?;
    let a = e.args();
    match (e.head_name(), a) {
        (Some("Plus"), [_, ..]) => a.iter().try_fold(Int::ZERO, |s, x| Ok(m(&s + &residue(cx, x, n)?))),
        (Some("Times"), [_, ..]) => a.iter().try_fold(Int::ONE, |s, x| Ok(m(&s * &residue(cx, x, n)?))),
        (Some("Power"), [b, k]) if k.as_int().is_some() => {
            let (b, k) = (residue(cx, b, n)?, k.as_int().cloned().unwrap_or(Int::ONE));
            cx.spend((k.bits() * n.bits()) as u64)?;
            let b = if k.is_neg() { inverse_of(cx, &b, n)? } else { b };
            Ok(b.modpow(&k.abs(), n))
        }
        _ => cx.refuse(No::Input, say!("{e} is no whole number, so it has no value modulo {n}", e, n = int(n.clone()))),
    }
}
pub fn inverse_of(cx: &mut Cx, a: &Int, n: &Int) -> R<Int> {
    if a.is_one() { return Ok(Int::ONE) }
    let (g, x, _) = a.div_floor(n).1.xgcd(n);
    if !g.is_one() { return cx.refuse(No::Undefined, say!("{a} has no inverse modulo {n}: both can be divided by {g}", a = int(a.clone()), n = int(n.clone()), g = int(g))) }
    Ok(x.div_floor(n).1)
}
pub fn value(cx: &mut Cx, a: &[Expr]) -> R {
    if let Some(r) = a[0].as_rat().filter(|r| !r.is_int()) { cx.note(say!("Here {r} is what gives {p} when it is multiplied by {q}. It is not the remainder of the fraction itself", r = Expr::rat(r.clone()), p = int(r.num().clone()), q = int(r.den().clone()))) }
    match open(cx, &a[1])? {
        Dom::Field(f) if f.degree() == 1 => { let v = element(cx, &f, &a[0], "a")?; done(write(&v, "a")) }
        Dom::Field(f) => { let root = root_of(&[&a[0]]); let v = element(cx, &f, &a[0], &root)?; let e = write(&v, &root); say_root(cx, &f, &root); done(e) }
        Dom::Ring(n, _) => residue(cx, &a[0], &n).map(|v| Out::Done(int(v))),
        _ => cx.refuse(No::Unsupported, "Ordinary numbers are worked out without a domain"),
    }
}
fn say_root(cx: &mut Cx, f: &Galois, root: &str) {
    cx.note(say!("Worked out with {m} = 0", m = domain::spelled(f.modulus(), root)));
}
pub fn inverse(cx: &mut Cx, a: &[Expr]) -> R {
    value(cx, &[call("Power", vec![a[0].clone(), Expr::from(-1)]), a[1].clone()])
}
/// How often an element has to be multiplied by itself to give 1.
pub fn order(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(200_000)?;
    match open(cx, &a[1])? {
        Dom::Field(f) => {
            let root = root_of(&[&a[0]]);
            let v = element(cx, &f, &a[0], &root)?;
            if v.is_empty() { return cx.refuse(No::Undefined, "0 multiplied by itself stays 0 and never becomes 1") }
            if f.degree() > 1 { say_root(cx, &f, &root) }
            match f.order(&v) { Some(n) => done(int(n)), None => long(cx) }
        }
        Dom::Ring(n, _) => {
            let v = residue(cx, &a[0], &n)?;
            inverse_of(cx, &v, &n)?;
            cx.value(&call("MultiplicativeOrder", vec![int(v), int(n)])).map(Out::Done)
        }
        _ => cx.refuse(No::Unsupported, "This works modulo a number and in finite fields"),
    }
}
/// `GeneratorCheck[3, IntegersModulo[17]]`
pub fn generates(cx: &mut Cx, a: &[Expr]) -> R {
    let Out::Done(n) = order(cx, a)? else { return cx.refuse(No::Unsupported, "The order of this element was not found") };
    let all = match open(cx, &a[1])? {
        Dom::Field(f) => &f.size() - &Int::ONE,
        Dom::Ring(n, _) => match cx.value(&call("EulerPhi", vec![int(n)]))?.as_int() { Some(u) => u.clone(), None => return long(cx) },
        _ => return cx.refuse(No::Unsupported, "This works modulo a number and in finite fields"),
    };
    let all = int(all);
    let says = if all.is_int(1) { format!("Yes: {} is the only element that has an inverse", a[0]) } else if n == all { format!("Yes: the powers of {} are all {n} elements that have an inverse", a[0]) } else { format!("No: the powers of {} are only {n} of the {all} elements that have an inverse", a[0]) };
    findings("GeneratorCheck", a, says, vec![("Order", n)])
}
/// The power of `base` that gives an element, by trying them.
pub fn log(cx: &mut Cx, a: &[Expr]) -> R {
    let f = need_field(cx, &a[2])?;
    let root = root_of(&[&a[0], &a[1]]);
    let (v, b) = (element(cx, &f, &a[0], &root)?, element(cx, &f, &a[1], &root)?);
    if v.is_empty() || b.is_empty() { return cx.refuse(No::Undefined, "0 is no power of anything but 0") }
    let Some(n) = f.order(&b).and_then(|n| n.to_u64()).filter(|n| *n <= 2_000_000) else { return cx.refuse(No::Unsupported, "The powers are tried one after the other here, up to 2 million of them, and there are more") };
    let mut now = f.one();
    for k in 0..n {
        if k % 1000 == 0 { cx.spend(1000 * (f.degree() * f.degree()) as u64)? }
        if now == v { return done(big(k)) }
        now = f.mul(&now, &b);
    }
    cx.refuse(No::Undefined, say!("No power of {b} is {v} there: its powers are only {n} of the elements", b = a[1], v = a[0], n = big(n)))
}

// ---------- polynomials ----------
/// The factors as a product.
fn product(lead: Expr, v: Vec<(Expr, usize)>) -> Expr {
    let mut t: Vec<Expr> = v.into_iter().map(|(e, k)| if k == 1 { e } else { call("Power", vec![e, Expr::from(k as i64)]) }).collect();
    if !lead.is_int(1) || t.is_empty() { t.insert(0, lead) }
    if t.len() == 1 { t.remove(0) } else { call("Times", t) }
}
fn taken_apart(cx: &mut Cx, f: &Galois, p: &P) -> R<(Vec<u64>, Vec<(P, usize)>)> {
    let d = p.degree().unwrap_or(0) as u64;
    cx.spend(20_000 + 200 * d * d * f.degree() as u64)?;
    let Some((lead, v)) = finite::factor(p) else { return long(cx) };
    // Multiplied out it is the polynomial again
    let whole = v.iter().try_fold(UPoly::new(f.clone(), vec![lead.clone()]), |w, (q, k)| (0..*k).try_fold(w, |w, _| w.mul(q)));
    if whole.as_ref() != Some(p) { return cx.refuse(No::Unsupported, "The factors do not multiply to the polynomial, so they are not given") }
    Ok((lead, v))
}
pub fn factor(cx: &mut Cx, a: &[Expr]) -> R {
    match open(cx, &a[1])? {
        Dom::Field(f) => {
            let n = names(cx, &f, &[&a[0]])?;
            let p = poly(cx, &f, &a[0], &n)?;
            if p.is_zero() { return done(Expr::from(0)) }
            let (lead, v) = taken_apart(cx, &f, &p)?;
            let out = product(write(&lead, &n.root), v.iter().map(|(q, k)| (write_poly(q, &n), *k)).collect());
            if v.len() == 1 && v[0].1 == 1 { cx.note(say!("It cannot be taken apart further over {d}", d = field_said(&f))) }
            explain(cx, &f, &n.root, &out);
            done(out)
        }
        Dom::Ring(n, _) => not_prime(cx, &n),
        Dom::Numbers('Q') => cx.value(&call("Factor", vec![a[0].clone()])).map(Out::Done),
        Dom::More(v) => cx.value(&call("Factor", vec![a[0].clone(), call("Rule", vec![Expr::sym("Extension"), if v.len() == 1 { v[0].clone() } else { Expr::list(v) }])])).map(Out::Done),
        Dom::Numbers(_) if by_formula(cx, &a[0], &a[1])?.is_some() => match by_formula(cx, &a[0], &a[1])? { Some(e) => done(e), None => long(cx) },
        Dom::Numbers(_) => cx.refuse(No::Unsupported, "Over the real and the complex numbers the factors come from the roots: Solve gives them. Factor[f, Extension -> Sqrt[2]] takes single roots along"),
    }
}
/// A polynomial of degree 1 or 2 over the real or the complex numbers, by the formula for its two roots.
fn by_formula(cx: &mut Cx, f: &Expr, over: &Expr) -> R<Option<Expr>> {
    let mut g = Gens::default();
    let Some(p) = to_poly(f, &mut g).filter(|_| g.all().len() == 1 && g.all()[0].as_sym().is_some()) else { return Ok(None) };
    let c = |k: u32| p.terms().find(|t| t.0.first().copied().unwrap_or(0) == k).map_or(Rat::zero(), |t| t.1.clone());
    let degree = p.terms().map(|t| t.0.first().copied().unwrap_or(0)).max().unwrap_or(0);
    if degree == 1 { return Ok(Some(f.clone())) }
    if degree != 2 { return Ok(None) }
    let disc = &(&c(1) * &c(1)) - &(&Rat::from(4) * &(&c(0) * &c(2)));
    if disc.is_neg() && over.args().get(1).and_then(Expr::as_str) == Some("R") { cx.note("It has no real root, so it cannot be taken apart further over the real numbers"); return Ok(Some(f.clone())) }
    let half = (&Rat::from(2) * &c(2)).recip();
    let x = g.all()[0].clone();
    let root = |sign: i64| call("Plus", vec![x.clone(), Expr::rat(&c(1) * &half), call("Times", vec![Expr::rat(&Rat::from(sign) * &half), call("Power", vec![Expr::rat(disc.clone()), Expr::rat(Rat::frac(1, 2))])])]);
    let parts = if disc.is_zero() { vec![call("Power", vec![root(1), Expr::from(2)])] } else { vec![root(-1), root(1)] };
    let out = cx.value(&call("Times", [Expr::rat(c(2))].into_iter().chain(parts).collect()))?;
    let test = cx.value(&call("Simplify", vec![call("Expand", vec![call("Plus", vec![out.clone(), call("Times", vec![Expr::from(-1), f.clone()])])])]))?;
    Ok(test.is_int(0).then_some(out))
}
pub fn irreducible(cx: &mut Cx, a: &[Expr]) -> R {
    let (yes, _) = apart(cx, a)?;
    done(Expr::bool(yes))
}
pub fn irreducible_said(cx: &mut Cx, a: &[Expr]) -> R {
    let (yes, parts) = apart(cx, a)?;
    let d = match open(cx, &a[1])? { Dom::Field(f) => field_said(&f), _ => said(&a[1]) };
    let rest = [("Irreducible", text(if yes { "yes" } else { "no" }))].into_iter().chain(parts.map(|p| ("As a product", p))).collect();
    findings("IrreducibleOver", a, if yes { format!("It is irreducible: over {d} it is no product of polynomials of lower degree") } else { format!("It is reducible: over {d} it can be taken apart") }, rest)
}
/// Is it irreducible, and if not, what is it the product of?
fn apart(cx: &mut Cx, a: &[Expr]) -> R<(bool, Option<Expr>)> {
    let d = open(cx, &a[1])?;
    if let Dom::Field(f) = &d {
        let n = names(cx, f, &[&a[0]])?;
        let p = poly(cx, f, &a[0], &n)?;
        if p.degree().is_none_or(|d| d == 0) { return cx.refuse(No::Input, "A number is neither irreducible nor reducible: the question is about polynomials of degree 1 or more") }
        let (lead, v) = taken_apart(cx, f, &p)?;
        let yes = v.len() == 1 && v[0].1 == 1;
        let out = product(write(&lead, &n.root), v.iter().map(|(q, k)| (write_poly(q, &n), *k)).collect());
        if !yes { explain(cx, f, &n.root, &out) }
        return Ok((yes, (!yes).then_some(out)));
    }
    if let Dom::Ring(n, _) = &d { return not_prime(cx, n) }
    let mut g = Gens::default();
    let Some(p) = to_poly(&a[0], &mut g).filter(|_| !g.all().is_empty() && g.all().iter().all(|x| x.as_sym().is_some())) else { return cx.refuse(No::Input, "This needs a polynomial with exact numbers") };
    if g.all().len() > 1 && !matches!(d, Dom::Numbers('Q')) { return cx.refuse(No::Unsupported, "Polynomials in several letters are taken apart over the rational numbers only") }
    let degree = p.terms().map(|t| t.0.first().copied().unwrap_or(0)).max().unwrap_or(0);
    cx.spend(100_000)?;
    match d {
        Dom::More(_) => { let v = cx.value(&call("Factor", vec![a[0].clone(), a[1].clone()]))?; let yes = degree == 1 || v.head_name() != Some("Times") && v.head_name() != Some("Power") || v.args_of("Times").is_some_and(|t| t.len() == 2 && t[0].as_rat().is_some() && t[1].head_name() == Some("Plus")); Ok((yes, (!yes).then_some(v))) }
        Dom::Numbers('C') => Ok((degree == 1, if degree == 2 { by_formula(cx, &a[0], &a[1])? } else { None })),
        Dom::Numbers('R') if degree != 2 => Ok((degree == 1, None)),
        Dom::Numbers('R') => {
            let c = |k: u32| p.terms().find(|t| t.0.first().copied().unwrap_or(0) == k).map_or(Rat::zero(), |t| t.1.clone());
            // Two roots, or one twice, unless b^2 - 4 a c is below 0
            let disc = &(&c(1) * &c(1)) - &(&Rat::from(4) * &(&c(0) * &c(2)));
            Ok((disc.is_neg(), if disc.is_neg() { None } else { by_formula(cx, &a[0], &a[1])? }))
        }
        _ => {
            let (_, v, whole) = factor_full(&p);
            if !whole { return long(cx) }
            let yes = v.len() == 1 && v[0].1 == 1;
            let out = if yes { None } else { Some(cx.value(&call("Factor", vec![a[0].clone()]))?) };
            Ok((yes, out))
        }
    }
}
/// Two polynomials over a field in the same letters.
fn two(cx: &mut Cx, a: &Expr, b: &Expr, d: &Expr) -> R<(Galois, Names, P, P)> {
    let f = need_field(cx, d)?;
    let n = names(cx, &f, &[a, b])?;
    let (p, q) = (poly(cx, &f, a, &n)?, poly(cx, &f, b, &n)?);
    cx.spend(1000 + 10 * (p.coeffs().len() * q.coeffs().len() * f.degree()) as u64)?;
    Ok((f, n, p, q))
}
fn given(cx: &mut Cx, f: &Galois, n: &Names, p: Option<P>) -> R {
    match p { Some(p) => { let e = write_poly(&p, n); explain(cx, f, &n.root, &e); done(e) } None => long(cx) }
}
pub fn gcd(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, n, p, q) = two(cx, &a[0], &a[1], &a[2])?;
    let g = monic(&f, p.gcd(&q));
    given(cx, &f, &n, g)
}
fn monic(f: &Galois, p: Option<P>) -> Option<P> {
    let p = p?;
    let Some(lead) = p.coeffs().last().cloned() else { return Some(p) };
    Some(UPoly::new(f.clone(), p.coeffs().iter().map(|c| f.div(c, &lead)).collect::<Option<_>>()?))
}
pub fn lcm(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, n, p, q) = two(cx, &a[0], &a[1], &a[2])?;
    if p.is_zero() || q.is_zero() { return done(Expr::from(0)) }
    let l = p.gcd(&q).and_then(|g| p.mul(&q.divrem(&g)?.0));
    let l = monic(&f, l);
    given(cx, &f, &n, l)
}
/// {g, {s, t}} with s p + t q = g
pub fn extended(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, n, p, q) = two(cx, &a[0], &a[1], &a[2])?;
    let c = |v: Vec<Vec<u64>>| UPoly::new(f.clone(), v);
    let run = || -> Option<[P; 3]> {
        let (mut r, mut s, mut t) = ([p.clone(), q.clone()], [c(vec![f.one()]), c(vec![])], [c(vec![]), c(vec![f.one()])]);
        let minus = |a: &P, k: &P, b: &P| Some(a.add(&c(k.mul(b)?.coeffs().iter().map(|x| f.neg(x)).collect())));
        while !r[1].is_zero() {
            let k = r[0].divrem(&r[1])?.0;
            for v in [&mut r, &mut s, &mut t] { let next = minus(&v[0], &k, &v[1])?; v.swap(0, 1); v[1] = next }
        }
        let by = match r[0].coeffs().last() { Some(l) => f.div(&f.one(), l)?, None => f.one() };
        let scale = |p: &P| c(p.coeffs().iter().map(|x| f.mul(x, &by)).collect());
        let out = [scale(&r[0]), scale(&s[0]), scale(&t[0])];
        (out[1].mul(&p)?.add(&out[2].mul(&q)?) == out[0]).then_some(out)
    };
    let Some([g, s, t]) = run() else { return long(cx) };
    let e = Expr::list(vec![write_poly(&g, &n), Expr::list(vec![write_poly(&s, &n), write_poly(&t, &n)])]);
    explain(cx, &f, &n.root, &e);
    done(e)
}
/// Quotient and remainder
pub fn division(cx: &mut Cx, a: &[Expr]) -> R {
    let (q, r) = divided(cx, a)?;
    done(Expr::list(vec![q, r]))
}
fn divided(cx: &mut Cx, a: &[Expr]) -> R<(Expr, Expr)> {
    let d = a.last().cloned().unwrap_or(Expr::from(0));
    let (f, n, p, q) = two(cx, &a[0], &a[1], &d)?;
    if a.len() > 3 && domain::letters(&Expr::list(a[..2].to_vec())).iter().any(|_| true) && !a[2].is_sym(&n.x) { return cx.refuse(No::Input, say!("The variable of these polynomials is {x}", x = n.x.clone())) }
    if q.is_zero() { return cx.refuse(No::Undefined, "This would divide by 0") }
    let Some((k, r)) = p.divrem(&q) else { return long(cx) };
    let (k, r) = (write_poly(&k, &n), write_poly(&r, &n));
    explain(cx, &f, &n.root, &Expr::list(vec![k.clone(), r.clone()]));
    Ok((k, r))
}
pub fn quotient(cx: &mut Cx, a: &[Expr]) -> R {
    divided(cx, a).map(|x| Out::Done(x.0))
}
pub fn remainder(cx: &mut Cx, a: &[Expr]) -> R {
    divided(cx, a).map(|x| Out::Done(x.1))
}
pub fn expand(cx: &mut Cx, a: &[Expr]) -> R {
    let d = open(cx, &a[1])?;
    // Several letters modulo a number: every coefficient by itself
    if let (true, [_, n]) = (domain::letters(&a[0]).len() > 1, a[1].args()) {
        if let Some(n) = n.as_int().filter(|_| matches!(d, Dom::Field(_) | Dom::Ring(..))) {
            let mut g = Gens::default();
            let Some(p) = to_poly(&a[0], &mut g).filter(|_| g.all().iter().all(|x| x.as_sym().is_some())) else { return cx.refuse(No::Input, say!("{e} is no polynomial with exact numbers", e = a[0])) };
            let mut sum = vec![Expr::from(0)];
            for (m, r) in p.terms() {
                cx.spend(100)?;
                let powers = m.iter().zip(g.all()).filter(|m| *m.0 > 0).map(|(k, x)| call("Power", vec![x.clone(), Expr::from(*k as i64)]));
                sum.push(call("Times", std::iter::once(int(residue(cx, &Expr::rat(r.clone()), n)?)).chain(powers).collect()));
            }
            return cx.value(&call("Plus", sum)).map(Out::Done);
        }
    }
    match d {
        Dom::Field(f) => { let n = names(cx, &f, &[&a[0]])?; let p = poly(cx, &f, &a[0], &n)?; given(cx, &f, &n, Some(p)) }
        Dom::Ring(m, _) => {
            let (c, x) = whole_poly(cx, &a[0], &m)?;
            done(match call("Plus", c.iter().enumerate().rev().filter(|c| !c.1.is_zero()).map(|(k, c)| { let p = call("Power", vec![Expr::sym(&x), Expr::from(k as i64)]); match (k, c.is_one()) { (0, _) => int(c.clone()), (_, true) => p, _ => call("Times", vec![int(c.clone()), p]) } }).collect()) {
                e if e.is_empty() => Expr::from(0),
                e => cx.value(&e)?,
            })
        }
        _ => cx.value(&call("Expand", vec![a[0].clone()])).map(Out::Done),
    }
}
/// A polynomial with whole coefficients modulo n, the lowest power first, and its letter.
fn whole_poly(cx: &mut Cx, e: &Expr, n: &Int) -> R<(Vec<Int>, String)> {
    let mut g = Gens::default();
    let p = to_poly(e, &mut g).filter(|_| g.all().len() < 2 && g.all().iter().all(|x| x.as_sym().is_some()));
    let Some(p) = p else { return cx.refuse(No::Input, say!("{e} is no polynomial in one letter with exact numbers", e)) };
    let mut c: Vec<Int> = vec![];
    for (m, r) in p.terms() {
        let k = m.first().copied().unwrap_or(0) as usize;
        if k > 2000 { return cx.refuse(No::Unsupported, "The degree is too large") }
        if c.len() <= k { c.resize(k + 1, Int::ZERO) }
        c[k] = residue(cx, &Expr::rat(r.clone()), n)?;
    }
    Ok((c, g.all().first().map_or("x".into(), Expr::to_string)))
}

// ---------- equations ----------
fn minus_right(e: &Expr) -> Option<Expr> {
    match e.args_of("Equal") { Some([a, b]) => Some(call("Plus", vec![a.clone(), call("Times", vec![Expr::from(-1), b.clone()])])), _ => None }
}
pub fn roots(cx: &mut Cx, a: &[Expr]) -> R {
    let x = domain::letters(&a[0]).into_iter().find(|x| x != "a").or_else(|| domain::letters(&a[0]).pop()).unwrap_or("x".into());
    let Out::Done(v) = solve(cx, &[a[0].clone(), Expr::sym(&x), a[1].clone()])? else { return long(cx) };
    done(Expr::list(items(&v).iter().filter_map(|r| r.at(0)?.args_of("Rule").map(|r| r[1].clone())).collect()))
}
const MOST: usize = 2000;
pub fn solve(cx: &mut Cx, a: &[Expr]) -> R {
    if a[0].is_list() || a[0].args_of("And").is_some() || a[1].is_list() { return system(cx, a) }
    let Some(e) = minus_right(&a[0]).or_else(|| (a[0].as_sym().is_none_or(|s| s.name() != "False" && s.name() != "True")).then(|| a[0].clone())) else { return cx.refuse(No::Input, "This is no equation") };
    let Some(x) = a[1].as_sym().map(|s| s.name().to_string()) else { return cx.refuse(No::Input, "The second argument is the letter that is looked for") };
    if let Some(y) = domain::letters(&e).into_iter().find(|y| *y != x && y != "a") { return cx.refuse(No::Unsupported, say!("One equation in one letter can be solved here, and {y} is in it as well", y)) }
    let rules = |v: Vec<Expr>| Expr::list(v.into_iter().map(|r| Expr::list(vec![call("Rule", vec![Expr::sym(&x), r])])).collect());
    let over = open(cx, &a[2])?;
    // Only in a field like GF(9) is a the element that makes it. Modulo 7 it is a letter whose value nobody has said
    if x != "a" && matches!(&over, Dom::Ring(..)) | matches!(&over, Dom::Field(f) if f.degree() == 1) && domain::letters(&e).iter().any(|y| y == "a") { return cx.refuse(No::Unsupported, "One equation in one letter can be solved here, and a is in it as well") }
    match over {
        Dom::Field(f) => {
            let n = Names { x: x.clone(), root: if x == "a" { "b".into() } else { "a".into() } };
            let p = poly(cx, &f, &e, &n)?;
            if p.is_zero() { return cx.refuse(No::Undefined, say!("Every element of {d} solves it", d = field_said(&f))) }
            let (_, v) = taken_apart(cx, &f, &p)?;
            let mut roots: Vec<Vec<u64>> = v.iter().filter(|q| q.0.degree() == Some(1)).filter_map(|(q, _)| f.div(&f.neg(&q.coeffs()[0]), &q.coeffs()[1])).collect();
            roots.sort_by(|a, b| a.len().cmp(&b.len()).then_with(|| a.iter().rev().cmp(b.iter().rev())));
            for r in &roots { if p.eval(r).is_none_or(|v| !v.is_empty()) { return cx.refuse(No::Unsupported, "A solution did not pass the test in the equation, so none is given") } }
            if roots.is_empty() { cx.note(say!("Nothing in {d} solves it", d = field_said(&f))) }
            let out = rules(roots.iter().map(|r| write(r, &n.root)).collect());
            explain(cx, &f, &n.root, &out);
            done(out)
        }
        Dom::Ring(n, parts) => {
            let (c, _) = whole_poly(cx, &e, &n)?;
            if c.iter().all(Int::is_zero) { return cx.refuse(No::Undefined, say!("Every whole number solves it modulo {n}", n = int(n))) }
            let v = ring_roots(cx, &c, &n, &parts)?;
            cx.note(if v.is_empty() { say!("No whole number solves it modulo {n}, which is {f}", n = int(n.clone()), f = domain::factors(&parts)) } else { say!("{n} is {f}, so it was solved modulo each power of a prime and put together", n = int(n.clone()), f = domain::factors(&parts)) });
            done(rules(v.into_iter().map(int).collect()))
        }
        d @ (Dom::Numbers('Q') | Dom::More(_)) => {
            // What lies in the field shows as a factor of degree 1 over it
            let v = factor(cx, &[e.clone(), a[2].clone()])?;
            let Out::Done(v) = v else { return long(cx) };
            let parts = v.args_of("Times").map_or(vec![v.clone()], <[Expr]>::to_vec);
            let mut roots = vec![];
            for p in parts.iter().map(|p| p.args_of("Power").filter(|a| a[1].as_int().is_some()).map_or(p.clone(), |a| a[0].clone())) {
                let c = cx.value(&call("CoefficientList", vec![p, a[1].clone()]))?;
                if let (2, Some(c0), Some(c1)) = (c.len(), c.at(0), c.at(1)) { roots.push(cx.value(&call("Simplify", vec![call("Times", vec![Expr::from(-1), c0, call("Power", vec![c1, Expr::from(-1)])])]))?) }
            }
            if roots.is_empty() { cx.note(say!("None of {d} solves it", d = if d == Dom::Numbers('Q') { "the rational numbers".into() } else { said(&a[2]) })) }
            done(rules(roots))
        }
        d => cx.value(&call("Solve", vec![a[0].clone(), a[1].clone()].into_iter().chain((d == Dom::Numbers('R')).then(|| Expr::sym("Reals"))).collect())).map(Out::Done),
    }
}
/// The roots modulo n: modulo each prime, then up its powers, then put together.
fn ring_roots(cx: &mut Cx, c: &[Int], n: &Int, parts: &[(Int, u32)]) -> R<Vec<Int>> {
    let at = |x: &Int, m: &Int| c.iter().rev().fold(Int::ZERO, |s, k| (&(&s * x) + k).div_floor(m).1);
    let slope = |x: &Int, m: &Int| c.iter().enumerate().skip(1).rev().fold(Int::ZERO, |s, (k, a)| (&(&s * x) + &(a * &Int::from(k as i64))).div_floor(m).1);
    let many = "There are more than 2000 solutions";
    let mut all = vec![Int::ZERO];
    let mut done = Int::ONE;
    for (p, e) in parts {
        let Some(f) = p.to_u64().and_then(Galois::prime) else { return cx.refuse(No::Unsupported, "A prime factor of the modulus is too large here") };
        let poly = UPoly::new(f.clone(), c.iter().map(|x| f.from_int(x)).collect());
        let mut roots: Vec<Int> = if poly.is_zero() {
            // Every residue; which of them go on is seen one power higher
            match p.to_i64().filter(|p| *p <= MOST as i64) { Some(p) => (0..p).map(Int::from).collect(), None => return cx.refuse(No::Unsupported, many) }
        } else {
            taken_apart(cx, &f, &poly)?.1.iter().filter(|q| q.0.degree() == Some(1)).map(|q| Int::from(f.neg(&q.0.coeffs()[0]).first().copied().unwrap_or(0))).collect()
        };
        let mut m = p.clone();
        for _ in 1..*e {
            let up = &m * p;
            let mut next = vec![];
            for r in &roots {
                cx.spend(10 * c.len() as u64)?;
                // f(r + t m) = f(r) + t m f'(r) modulo m p
                let (v, s) = (at(r, &up), slope(r, p));
                if s.is_zero() {
                    if v.is_zero() { let Some(q) = p.to_i64().filter(|q| roots.len() * *q as usize <= 4 * MOST) else { return cx.refuse(No::Unsupported, many) }; next.extend((0..q).map(|t| r + &(&m * &Int::from(t)))) }
                } else {
                    let t = (-&(&v.divrem(&m).0 * &inverse_of(cx, &s, p)?)).div_floor(p).1;
                    next.push(r + &(&m * &t));
                }
            }
            (roots, m) = (next, up);
        }
        if all.len() * roots.len() > MOST { return cx.refuse(No::Unsupported, many) }
        let back = inverse_of(cx, &done, &m)?;
        all = all.iter().flat_map(|a| roots.iter().map(|r| a + &(&done * &(&(r - a) * &back).div_floor(&m).1)).collect::<Vec<_>>()).collect();
        done = &done * &m;
        if roots.is_empty() { return Ok(vec![]) }
    }
    all.sort();
    if all.iter().any(|x| !at(x, n).is_zero()) { return cx.refuse(No::Unsupported, "A solution did not pass the test in the equation, so none is given") }
    Ok(all)
}
/// Several linear equations.
fn system(cx: &mut Cx, a: &[Expr]) -> R {
    let eqs = if a[0].is_list() { items(&a[0]) } else { a[0].args_of("And").map_or(vec![a[0].clone()], <[Expr]>::to_vec) };
    let vars = if a[1].is_list() { items(&a[1]) } else { vec![a[1].clone()] };
    let mut g = Gens::default();
    vars.iter().for_each(|v| { g.index(v); });
    let (mut m, mut b) = (vec![], vec![]);
    for e in &eqs {
        let Some(p) = minus_right(e).and_then(|e| to_poly(&e, &mut g)).filter(|_| g.all().len() == vars.len()) else { return cx.refuse(No::Unsupported, "Several equations at once can be solved here if they are linear in the letters that are looked for") };
        let mut row = vec![Expr::from(0); vars.len()];
        let mut right = Expr::from(0);
        for (k, c) in p.terms() {
            match k.iter().sum::<u32>() { 0 => right = Expr::rat(-c), 1 => row[k.iter().position(|x| *x == 1).unwrap_or(0)] = Expr::rat(c.clone()), _ => return cx.refuse(No::Unsupported, "Several equations at once can be solved here only if they are linear") }
        }
        m.push(Expr::list(row));
        b.push(right);
    }
    let Some(v) = crate::matrix::solution(cx, &Expr::list(m), &Expr::list(b), &a[2])? else { cx.note("No choice of the letters solves all of them"); return done(Expr::list(vec![])) };
    done(Expr::list(vec![Expr::list(vars.iter().zip(v).map(|(x, v)| call("Rule", vec![x.clone(), v])).collect())]))
}

// ---------- the smallest polynomial with a given root ----------
type Q = Vec<Rat>;
pub fn minimal(cx: &mut Cx, a: &[Expr]) -> R {
    let c = root_poly(cx, &a[0])?;
    // Whole coefficients without a common factor
    let l = c.iter().fold(Int::ONE, |l, x| l.lcm(x.den()));
    let whole: Vec<Int> = c.iter().map(|x| (x * &Rat::from(l.clone())).num().clone()).collect();
    let g = whole.iter().fold(Int::ZERO, |g, x| g.gcd(x));
    // Without a letter it is a function, which can be put before its argument
    let bare = a[1].is_sym("Automatic");
    let slot = call("Slot", vec![int(Int::ONE)]);
    let x = if bare { &slot } else { &a[1] };
    let v: Vec<Expr> = whole.iter().enumerate().filter(|c| !c.1.is_zero()).map(|(k, c)| { let c = int(c.divrem(&g).0); if k == 0 { c } else { call("Times", vec![c, call("Power", vec![x.clone(), Expr::from(k as i64)])]) } }).collect();
    let f = cx.value(&call("Plus", v))?;
    Ok(Out::Done(if bare { call("Function", vec![f]) } else { f }))
}
/// Over the rationals, monic, the lowest power first.
fn root_poly(cx: &mut Cx, e: &Expr) -> R<Q> {
    cx.spend(5000)?;
    if let Some(r) = e.as_rat() { return Ok(vec![-&r, Rat::one()]) }
    let a = e.args();
    match (e.head_name(), a) {
        (Some(h @ ("Plus" | "Times")), [_, _, ..]) => {
            let mut now = root_poly(cx, &a[0])?;
            for k in 1..a.len() { let next = root_poly(cx, &a[k])?; now = joined(cx, &now, &next, h == "Plus", &call(h, a[..=k].to_vec()))? }
            Ok(now)
        }
        (Some("Power"), [b, k]) if k.as_rat().is_some() => {
            let (p, k) = (root_poly(cx, b)?, k.as_rat().unwrap_or(Rat::one()));
            let (Some(n), Some(m)) = (k.num().to_i64(), k.den().to_i64().filter(|m| *m <= 60)) else { return cx.refuse(No::Unsupported, "This exponent is too large") };
            if (p.len() - 1) as i64 * m > 60 || n.abs() > 60 { return cx.refuse(No::Unsupported, "The degree would be above 60") }
            // The m-th root is a root of p(x^m), then its n-th power
            let mut q = vec![Rat::zero(); (p.len() - 1) * m as usize + 1];
            for (k, c) in p.iter().enumerate() { q[k * m as usize] = c.clone() }
            let root = call("Power", vec![b.clone(), Expr::rat(Rat::frac(1, m))]);
            let q = chosen(cx, q, &root)?;
            if n == 1 { return Ok(q) }
            let c = companion(&q);
            let mut v = vec![unit(c.len())];
            for _ in 0..c.len() { let mut w = v[v.len() - 1].clone(); for _ in 0..n.abs() { w = apply(&c, &w) } v.push(w) }
            let mut q = dependent(cx, v)?;
            if n < 0 { if q[0].is_zero() { return cx.refuse(No::Undefined, "This would divide by 0") } q.reverse(); let l = q[q.len() - 1].recip(); q.iter_mut().for_each(|x| *x = &*x * &l) }
            chosen(cx, q, e)
        }
        // i, and numbers such as 2 + 3 i
        _ => {
            let parts = cx.value(&Expr::list(vec![call("Re", vec![e.clone()]), call("Im", vec![e.clone()])]))?;
            match (parts.at(0).and_then(|x| x.as_rat()), parts.at(1).and_then(|x| x.as_rat())) {
                (Some(r), Some(i)) => Ok(vec![&(&r * &r) + &(&i * &i), &r * &Rat::from(-2), Rat::one()]),
                _ => cx.refuse(No::Unsupported, say!("{e} is not built of whole numbers and roots, so its polynomial is not found here", e)),
            }
        }
    }
}
fn companion(p: &Q) -> Vec<Q> {
    let n = p.len() - 1;
    (0..n).map(|i| (0..n).map(|j| if j + 1 == n { -&p[i] } else { Rat::from((i == j + 1) as i64) }).collect()).collect()
}
fn unit(n: usize) -> Q {
    (0..n).map(|k| Rat::from((k == 0) as i64)).collect()
}
fn apply(m: &[Q], v: &Q) -> Q {
    m.iter().map(|r| r.iter().zip(v).filter(|(a, b)| !a.is_zero() && !b.is_zero()).fold(Rat::zero(), |s, (a, b)| &s + &(a * b))).collect()
}
/// The polynomial of a sum or product: multiplication by it is a matrix on the products of powers of both.
fn joined(cx: &mut Cx, p: &Q, q: &Q, plus: bool, e: &Expr) -> R<Q> {
    let (n, m) = (p.len() - 1, q.len() - 1);
    if n * m > 60 { return cx.refuse(No::Unsupported, "The degree would be above 60") }
    cx.spend((n * m) as u64 * (n * m) as u64 * 200)?;
    let (a, b) = (companion(p), companion(q));
    // v stands for the sum of v[i m + j] a^i b^j
    let left = |v: &Q| -> Q { let mut w = vec![Rat::zero(); n * m]; for j in 0..m { let c: Q = (0..n).map(|i| v[i * m + j].clone()).collect(); for (i, x) in apply(&a, &c).into_iter().enumerate() { w[i * m + j] = x } } w };
    let right = |v: &Q| -> Q { (0..n).flat_map(|i| apply(&b, &v[i * m..(i + 1) * m].to_vec())).collect() };
    let mut v = vec![unit(n * m)];
    for _ in 0..n * m { let last = &v[v.len() - 1]; let next = if plus { left(last).iter().zip(right(last)).map(|(x, y)| x + &y).collect() } else { left(&right(last)) }; v.push(next) }
    let r = dependent(cx, v)?;
    chosen(cx, r, e)
}
/// The first vector that the ones before it make up, as a polynomial.
fn dependent(cx: &mut Cx, v: Vec<Q>) -> R<Q> {
    let columns = (0..v[0].len()).map(|i| v.iter().map(|w| w[i].clone()).collect()).collect();
    let Some((m, lead)) = quod_poly::linear::reduced(&quod_num::Rationals, &columns) else { return long(cx) };
    let k = (0..v.len()).find(|k| !lead.contains(k)).unwrap_or(v.len() - 1);
    Ok((0..=k).map(|i| if i == k { Rat::one() } else { -&m[i][k] }).collect())
}
/// Of the factors the one that has the number as a root: with 30 digits the others are not 0 there, and one has to be.
fn chosen(cx: &mut Cx, p: Q, e: &Expr) -> R<Q> {
    let mut g = Gens::default();
    let x = Expr::sym("x");
    g.index(&x);
    let mut whole = Poly::zero();
    for (k, c) in p.iter().enumerate() { if let Some(t) = Poly::constant(c.clone()).try_mul(&Poly::var_pow(0, k as u32)) { whole = whole.plus(t) } }
    let (_, v, sure) = factor_full(&whole);
    if !sure { return long(cx) }
    let mut found = vec![];
    for (q, _) in v {
        let at = if p.len() == 2 { Expr::from(0) } else { cx.value(&call("Abs", vec![call("N", vec![from_poly(&q, &g).subst_raw(&x, e), Expr::from(30)])]))? };
        if cx.value(&call("Less", vec![at, Expr::rat(Rat::new(Int::ONE, Int::from(10).pow(12)))]))?.is_sym("True") { found.push(q) }
    }
    let [q] = &found[..] else { return cx.refuse(No::Unsupported, "Which of the possible polynomials it is could not be decided") };
    let mut c: Q = vec![];
    for (m, r) in q.terms() { let k = m.first().copied().unwrap_or(0) as usize; if c.len() <= k { c.resize(k + 1, Rat::zero()) } c[k] = r.clone() }
    let l = c[c.len() - 1].recip();
    Ok(c.iter().map(|x| x * &l).collect())
}
