//! What there is in a domain: its elements, tables of + and ×, what has an inverse, what makes all the rest.
use crate::domain::{self, call, factors, modulo, open, spelled, text, write, Dom};
use crate::work::{done, findings, int, long};
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;
use quod_num::{prime, Int, Ring};
use quod_poly::{dense::UPoly, finite, finite::Galois};

/// Sums and products of numbered elements, 0 first and 1 second, and how each is written.
struct Small {
    n: usize,
    show: Vec<Expr>,
    plus: Vec<Vec<usize>>,
    times: Vec<Vec<usize>>,
}
fn small(cx: &mut Cx, d: &Expr, most: u64, what: &'static str) -> R<Small> {
    let dom = open(cx, d)?;
    let size = match &dom { Dom::Field(f) => f.size(), Dom::Ring(n, _) => n.clone(), _ => return cx.refuse(No::Input, "There are infinitely many numbers in it") };
    let Some(n) = size.to_u64().filter(|n| *n <= most) else { return cx.refuse(No::Unsupported, say!("{what} is made for up to {most} elements, and there are {size}", what, most = int(Int::from(most)), size = int(size))) };
    cx.spend(n * n * 40)?;
    let n = n as usize;
    Ok(match dom {
        Dom::Field(f) if f.degree() > 1 => {
            let v: Vec<Vec<u64>> = (0..n as u64).map(|k| f.nth(k)).collect();
            let place = |x: Vec<u64>| x.iter().rev().fold(0, |s, c| s * f.characteristic() + c) as usize;
            let table = |by: &dyn Fn(&Vec<u64>, &Vec<u64>) -> Vec<u64>| v.iter().map(|a| v.iter().map(|b| place(by(a, b))).collect()).collect();
            Small { n, show: v.iter().map(|x| write(x, "a")).collect(), plus: table(&|a, b| f.add(a, b)), times: table(&|a, b| f.mul(a, b)) }
        }
        _ => {
            let table = |by: fn(usize, usize) -> usize| (0..n).map(|a| (0..n).map(|b| by(a, b) % n).collect()).collect();
            Small { n, show: (0..n).map(|k| Expr::from(k as i64)).collect(), plus: table(|a, b| a + b), times: table(|a, b| a * b) }
        }
    })
}
fn table(cx: &mut Cx, d: &Expr, plus: bool) -> R {
    let s = small(cx, d, 17, "A table")?;
    let bold = |e: Expr| call("Style", vec![e, Expr::sym("Bold")]);
    let mut rows = vec![Expr::list([text(if plus { "+" } else { "×" })].into_iter().chain(s.show.iter().cloned()).map(bold).collect())];
    for a in 0..s.n { rows.push(Expr::list([bold(s.show[a].clone())].into_iter().chain((0..s.n).map(|b| s.show[if plus { s.plus[a][b] } else { s.times[a][b] }].clone())).collect())) }
    if let Dom::Field(f) = open(cx, d)? { if f.degree() > 1 { cx.note(say!("a is the element that makes the field: {m} = 0", m = spelled(f.modulus(), "a"))) } }
    let rule = |a: &str, b: &str| call("Rule", vec![Expr::sym(a), Expr::sym(b)]);
    done(call("Grid", vec![Expr::list(rows), rule("Frame", "All"), rule("Alignment", "Center")]))
}
pub fn addition(cx: &mut Cx, a: &[Expr]) -> R {
    table(cx, &a[0], true)
}
pub fn multiplication(cx: &mut Cx, a: &[Expr]) -> R {
    table(cx, &a[0], false)
}
fn pick(cx: &mut Cx, d: &Expr, what: &'static str, keep: impl Fn(&Small, usize) -> bool) -> R {
    let s = small(cx, d, 1000, what)?;
    done(Expr::list((0..s.n).filter(|k| keep(&s, *k)).map(|k| s.show[k].clone()).collect()))
}
pub fn elements(cx: &mut Cx, a: &[Expr]) -> R {
    pick(cx, &a[0], "This list", |_, _| true)
}
/// What has an inverse
pub fn units(cx: &mut Cx, a: &[Expr]) -> R {
    pick(cx, &a[0], "This list", |s, k| s.times[k].contains(&1))
}
pub fn zero_divisors(cx: &mut Cx, a: &[Expr]) -> R {
    let out = pick(cx, &a[0], "This list", |s, k| k > 0 && s.times[k].iter().skip(1).any(|x| *x == 0))?;
    if matches!(&out, quod_area::Out::Done(e) if e.is_empty()) { cx.note("There are none: a product is 0 only if one of the factors is") }
    Ok(out)
}
pub fn squares(cx: &mut Cx, a: &[Expr]) -> R {
    pick(cx, &a[0], "This list", |s, k| k > 0 && (1..s.n).any(|j| s.times[j][j] == k))
}
/// Elements whose powers are all that have an inverse
pub fn generators(cx: &mut Cx, a: &[Expr]) -> R {
    let s = small(cx, &a[0], 1000, "This list")?;
    let units = (0..s.n).filter(|k| s.times[*k].contains(&1)).count();
    cx.spend((s.n * s.n) as u64 * 10)?;
    let order = |k: usize| { let (mut x, mut n) = (k, 1); while x != 1 && n <= s.n { x = s.times[x][k]; n += 1 } n };
    let v: Vec<Expr> = (1..s.n).filter(|k| s.times[*k].contains(&1) && order(*k) == units).map(|k| s.show[k].clone()).collect();
    if v.is_empty() { cx.note("There is none: no single element has all that have an inverse among its powers") } else { cx.note(say!("The powers of each of them are all {units} elements that have an inverse", units)) }
    done(Expr::list(v))
}
/// How many numbers below n have an inverse, by the primes of n.
fn phi(f: &[(Int, u32)]) -> Int {
    f.iter().fold(Int::ONE, |s, (p, e)| &s * &(&p.pow(*e as u64 - 1) * &(p - &Int::ONE)))
}
pub fn facts(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(100_000)?;
    match open(cx, &a[0])? {
        Dom::Field(f) => {
            let q = f.size();
            let mut rest = vec![("Elements", int(q.clone())), ("Characteristic", int(Int::from(f.characteristic())))];
            if f.degree() > 1 { rest.extend([("Degree", Expr::from(f.degree() as i64)), ("Made by", text(format!("{} = 0", spelled(f.modulus(), "a"))))]) }
            rest.push(("With an inverse", int(&q - &Int::ONE)));
            // The first element whose powers are all others
            let (parts, whole) = prime::factor(&(&q - &Int::ONE));
            if whole {
                let one = f.one();
                let all = |x: &Vec<u64>| parts.iter().all(|(p, _)| f.pow(x, &(&q - &Int::ONE).divrem(p).0) != one);
                let from = if f.degree() > 1 { f.characteristic() } else { 1 };
                if let Some(g) = (from..from.saturating_add(2000)).map(|k| f.nth(k)).find(|x| !x.is_empty() && all(x)) { rest.push(("Its powers are all but 0", write(&g, "a"))) }
            }
            let says = if f.degree() == 1 { format!("Modulo {q} there is a field, because {q} is prime: every number but 0 has an inverse") } else { format!("GF({}) is a field: every element but 0 has an inverse", q) };
            findings("DomainFacts", a, says, rest)
        }
        Dom::Ring(n, f) => {
            let p = &f[0].0;
            let u = phi(&f);
            let says = format!("Modulo {n} there is no field, because {n} is {}: {p} times {} is 0 there, and {p} has no inverse", factors(&f), n.divrem(p).0);
            findings("DomainFacts", a, says, vec![("Elements", int(n.clone())), ("With an inverse", int(u.clone())), ("Zero divisors", int(&(&n - &u) - &Int::ONE))])
        }
        d => {
            let (says, field) = match d { Dom::Numbers('C') => ("The complex numbers are a field, and every polynomial has a root there", true), Dom::Numbers('R') => ("The real numbers are a field", true), _ => ("The rational numbers are a field", true) };
            findings("DomainFacts", a, says.into(), vec![("Field", Expr::bool(field)), ("Elements", text("infinitely many"))])
        }
    }
}
pub fn is_field(cx: &mut Cx, a: &[Expr]) -> R {
    match open(cx, &a[0])? {
        Dom::Field(f) => findings("FieldCheck", a, if f.degree() == 1 { format!("Yes: {} is prime, so every number but 0 has an inverse modulo {0}", f.characteristic()) } else { format!("Yes: {} cannot be taken apart modulo {}, so every element but 0 has an inverse", spelled(f.modulus(), "x"), f.characteristic()) }, vec![("Field", Expr::bool(true))]),
        Dom::Ring(n, f) => { let p = &f[0].0; let q = n.divrem(p).0; findings("FieldCheck", a, format!("No: {p} · {q} = {n} is 0 modulo {n}, so {p} has no inverse"), vec![("Field", Expr::bool(false))]) }
        _ => findings("FieldCheck", a, "Yes: every number but 0 has an inverse in it".into(), vec![("Field", Expr::bool(true))]),
    }
}
/// The monic irreducible polynomials of a degree, and by a formula how many there are.
pub fn irreducibles(cx: &mut Cx, a: &[Expr]) -> R {
    let f = domain::need_field(cx, &a[0])?;
    let Some(n) = a[1].as_i64().filter(|n| (1..=64).contains(n)) else { return cx.refuse(No::Input, "The degree is a whole number from 1 to 64") };
    let q = f.size();
    // (1/n) times the sum of mu(d) q^(n/d) over the divisors d of n
    let mu = |mut d: i64| { let mut s = 1; let mut p = 2; while d > 1 { if d % p == 0 { d /= p; if d % p == 0 { return 0 } s = -s } p += 1 } s };
    let sum = (1..=n).filter(|d| n % d == 0).fold(Int::ZERO, |s, d| &s + &(&Int::from(mu(d)) * &q.pow((n / d) as u64)));
    let count = sum.divrem(&Int::from(n)).0;
    let all = q.pow(n as u64);
    let Some(total) = all.to_u64().filter(|t| *t <= 5000 && count <= Int::from(400)) else { return cx.refuse(No::Unsupported, say!("There are {count} of them, too many to list. FiniteField[p, n] shows the first", count = int(count))) };
    cx.spend(total * 300 * n as u64)?;
    let mut v = vec![];
    let names = domain::Names { x: "x".into(), root: "a".into() };
    let size = q.to_u64().unwrap_or(2);
    for k in 0..total {
        let mut k = k;
        let c = (0..n).map(|_| { let c = f.nth(k % size); k /= size; c }).chain([f.one()]).collect();
        let p = UPoly::new(f.clone(), c);
        match finite::irreducible(&p) { Some(true) => v.push(domain::write_poly(&p, &names)), Some(false) => {} None => return long(cx) }
    }
    if Int::from(v.len() as i64) != count { return cx.refuse(No::Unsupported, "The list and the formula for its length do not agree, so nothing is given") }
    cx.note(say!("There are {count}, with leading coefficient 1", count = int(count)));
    done(Expr::list(v))
}
/// The field with a certain size said as such, for the reader.
pub fn of_size(q: u64) -> Option<Expr> {
    let (f, whole) = prime::factor(&Int::from(q));
    let [(p, k)] = &f[..] else { return None };
    if !whole { return None }
    if *k == 1 { return Some(modulo(Int::from(q))) }
    let p = p.to_u64()?;
    Some(domain::field(p, Galois::first(p, *k as usize)?.modulus()))
}
