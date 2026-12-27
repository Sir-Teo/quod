//! Lattices: all whole combinations of some vectors. Short vectors in them, by the method of Lenstra, Lenstra and Lovász with
//! whole numbers only, and what follows from short vectors: relations between numbers and polynomials with a given root.
use crate::tool::*;
use quod_area::{say, Basis, Cx, No, R};
use quod_expr::{Expr, Node};
use quod_num::{Int, Rat};

type Row = Vec<Int>;
fn rows(e: &Expr) -> Option<Vec<Row>> {
    let row = |r: Expr| (0..if r.is_list() { r.len() } else { 0 }).map(|k| r.at(k)?.as_int().cloned()).collect::<Option<Row>>();
    let v: Vec<Row> = (0..if e.is_list() { e.len() } else { 0 }).map(|k| row(e.at(k)?)).collect::<Option<_>>()?;
    (!v.is_empty() && !v[0].is_empty() && v.iter().all(|r| r.len() == v[0].len())).then_some(v)
}
pub fn is_lattice(e: &Expr) -> bool {
    rows(e).is_some_and(|v| v.len() >= 2 && v.len() <= v[0].len() && v.len() <= 40)
}
pub fn is_flat(e: &Expr) -> bool {
    rows(e).is_some_and(|v| v.len() == 2 && v[0].len() == 2)
}
fn dot(a: &Row, b: &Row) -> Int {
    a.iter().zip(b).fold(Int::ZERO, |s, (x, y)| &s + &(x * y))
}
fn near(a: &Int, b: &Int) -> Int {
    (&(a * &i(2)) + b).div_floor(&(b * &i(2))).0
}
/// The reduced rows, and what the method knows of them: d[k] is the squared volume of the first k, l[i][j] the part of row i
/// along row j, times d[j + 1]. `None` if the rows depend on each other.
struct Reduced { b: Vec<Row>, d: Vec<Int>, l: Vec<Row> }
fn lll(cx: &mut Cx, mut b: Vec<Row>) -> R<Option<Reduced>> {
    let n = b.len();
    let (mut d, mut l) = (vec![Int::ONE; n + 1], vec![vec![Int::ZERO; n]; n]);
    for a in 0..n {
        for j in 0..=a {
            let mut u = dot(&b[a], &b[j]);
            for k in 0..j { u = (&(&d[k + 1] * &u) - &(&l[a][k] * &l[j][k])).divrem(&d[k]).0 }
            if j < a { l[a][j] = u } else if u.is_zero() { return Ok(None) } else { d[a + 1] = u }
        }
    }
    let mut k = 1;
    while k < n {
        cx.spend((20 * n * b[0].len()) as u64 + d[k].bits() as u64)?;
        let shorten = |b: &mut Vec<Row>, l: &mut Vec<Row>, d: &[Int], j: usize| {
            // Exactly a half stays, as in most programs
            if &l[k][j].abs() * &i(2) <= d[j + 1] { return }
            let q = near(&l[k][j], &d[j + 1]);
            for c in 0..b[k].len() { b[k][c] = &b[k][c] - &(&q * &b[j][c]) }
            l[k][j] = &l[k][j] - &(&q * &d[j + 1]);
            for c in 0..j { l[k][c] = &l[k][c] - &(&q * &l[j][c]) }
        };
        shorten(&mut b, &mut l, &d, k - 1);
        let m = l[k][k - 1].clone();
        // Lovász: a vector that is much shorter than the one before changes places with it
        if &(&d[k + 1] * &d[k - 1]) * &i(4) < &(&(&d[k] * &d[k]) * &i(3)) - &(&(&m * &m) * &i(4)) {
            b.swap(k, k - 1);
            for j in 0..k - 1 { let t = l[k][j].clone(); l[k][j] = std::mem::replace(&mut l[k - 1][j], t) }
            let new = (&(&d[k - 1] * &d[k + 1]) + &(&m * &m)).divrem(&d[k]).0;
            for r in l.iter_mut().skip(k + 1) {
                let t = r[k].clone();
                r[k] = (&(&d[k + 1] * &r[k - 1]) - &(&m * &t)).divrem(&d[k]).0;
                r[k - 1] = (&(&new * &t) + &(&m * &r[k])).divrem(&d[k + 1]).0;
            }
            d[k] = new;
            k = (k - 1).max(1);
        } else {
            for j in (0..k - 1).rev() { shorten(&mut b, &mut l, &d, j) }
            k += 1;
        }
    }
    Ok(Some(Reduced { b, d, l }))
}
fn list(b: &[Row]) -> Expr {
    Expr::list(b.iter().map(row).collect())
}
fn row(r: &Row) -> Expr {
    Expr::list(r.iter().map(|x| Expr::int(x.clone())).collect())
}
fn open(cx: &mut Cx, e: &Expr) -> R<Reduced> {
    let v = rows(e).unwrap_or_default();
    match lll(cx, v)? { Some(r) => Ok(r), None => cx.refuse(No::Input, "These vectors depend on each other: one of them is a combination of the others. Leave it out") }
}
pub fn reduce(cx: &mut Cx, a: &[Expr]) -> R {
    let r = open(cx, &a[0])?;
    cx.note("The same lattice with short vectors that are nearly at right angles, by the method of Lenstra, Lenstra and Lovász with the factor 3/4. The first one is often the shortest of all, and need not be");
    done(list(&r.b))
}
/// The shortest vector: all combinations that could be shorter are tried, in fractions.
fn shortest(cx: &mut Cx, r: &Reduced) -> R<Row> {
    let n = r.b.len();
    fn go(cx: &mut Cx, r: &Reduced, k: usize, x: &mut Row, had: &Rat, best: &mut (Rat, Row)) -> R<()> {
        cx.spend(200)?;
        let (len, n) = (Rat::new(r.d[k + 1].clone(), r.d[k].clone()), x.len());
        let c = (k + 1..n).fold(Rat::zero(), |s, j| &s + &Rat::new(&x[j] * &r.l[j][k], r.d[k + 1].clone()));
        let mid = (&Rat::frac(1, 2) - &c).floor();
        for way in [1i64, -1] {
            let mut t = if way == 1 { mid.clone() } else { &mid - &Int::ONE };
            loop {
                let u = &Rat::from(t.clone()) + &c;
                let sum = had + &(&(&u * &u) * &len);
                if sum >= best.0 { break }
                x[k] = t.clone();
                if k > 0 { go(cx, r, k - 1, x, &sum, best)? } else if x.iter().any(|x| !x.is_zero()) { *best = (sum, x.clone()) }
                t = &t + &i(way);
            }
        }
        x[k] = Int::ZERO;
        Ok(())
    }
    let k = (0..n).min_by(|a, b| dot(&r.b[*a], &r.b[*a]).cmp(&dot(&r.b[*b], &r.b[*b]))).unwrap_or(0);
    let mut one = vec![Int::ZERO; n];
    one[k] = Int::ONE;
    let mut best = (Rat::from(dot(&r.b[k], &r.b[k])), one);
    go(cx, r, n - 1, &mut vec![Int::ZERO; n], &Rat::zero(), &mut best)?;
    let v: Row = (0..r.b[0].len()).map(|c| (0..n).fold(Int::ZERO, |s, k| &s + &(&best.1[k] * &r.b[k][c]))).collect();
    Ok(if v.iter().find(|x| !x.is_zero()).is_some_and(Int::is_neg) { v.iter().map(|x| -x).collect() } else { v })
}
pub fn facts(cx: &mut Cx, a: &[Expr]) -> R {
    let r = open(cx, &a[0])?;
    let n = r.b.len();
    if n > 12 { return cx.refuse(No::Unsupported, "The shortest vector of all is looked for with up to 12 vectors; LatticeReduce gives short ones for more") }
    let v = shortest(cx, &r)?;
    let q = dot(&v, &v);
    let root = |cx: &mut Cx, n: Int| ask(cx, "Sqrt[nn]", &[("nn", &Expr::int(n))]);
    let (len, vol) = (root(cx, q)?, root(cx, r.d[n].clone())?);
    let text = v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(", ");
    findings("ShortestVector", a, format!("No vector of this lattice apart from 0 is shorter than ({text})"), vec![("Shortest vector", row(&v)), ("Its length", len), ("Volume of one cell", vol), ("Short vectors that make the lattice", list(&r.b))])
}

// ---------- relations between numbers ----------
/// The number to so many digits, as a fraction, and how many of them can be trusted
fn digits(cx: &mut Cx, e: &Expr, want: u32) -> R<Option<(Rat, u32)>> {
    if let Some(r) = e.as_rat() { return Ok(Some((r, want))) }
    if let Node::Dec(r, d) = e.node() { return Ok(Some((r.clone(), (*d).min(want)))) }
    // A decimal has the digits that were typed: 1.41421356 are nine
    let shown = |t: &str| (t.bytes().filter(u8::is_ascii_digit).count() - t.trim_start_matches('-').bytes().take_while(|c| b"0.".contains(c)).filter(|c| *c == b'0').count()) as u32;
    if let Some(t) = e.as_str() { return Ok(Rat::parse(t).map(|r| (r, shown(t).min(want)))) }
    if let Some(x) = e.as_real() { let t = x.to_string(); return Ok(Rat::parse(&t).map(|r| (r, shown(&t).min(15)))) }
    let v = cx.quietly(&Expr::call("N", vec![e.clone(), Expr::from(want as i64)]), 60_000_000)?;
    Ok(v.and_then(|v| match v.node() { Node::Dec(r, d) => Some((r.clone(), (*d).min(want))), Node::Real(x) => Rat::from_f64(*x).map(|r| (r, 15)), _ => v.as_rat().map(|r| (r, want)) }))
}
/// Whole numbers, not all 0, with a sum of products that is 0 as far as p digits show, and small enough to be no accident.
fn relation(cx: &mut Cx, x: &[Rat], p: u32) -> R<Option<Row>> {
    let n = x.len();
    let ten = i(10).pow(p as u64);
    let b = (0..n).map(|k| (0..n).map(|j| i((j == k) as i64)).chain([(&(&x[k] * &Rat::from(ten.clone())) + &Rat::frac(1, 2)).floor()]).collect()).collect();
    let Some(r) = lll(cx, b)? else { return Ok(None) };
    let v = &r.b[0];
    // So many digits does it take to write the numbers down. If they are not many fewer than p, some would fit any number
    let size: f64 = v.iter().map(|x| (2.0 * x.abs().to_f64() + 1.0).log10()).sum();
    Ok((size < p as f64 - 4.0).then(|| { let v = v[..n].to_vec(); if v.iter().find(|x| !x.is_zero()).is_some_and(Int::is_neg) { v.iter().map(|x| -x).collect() } else { v } }))
}
fn exact(e: &Expr) -> bool {
    !e.any(&mut |t| matches!(t.node(), Node::Real(_) | Node::Dec(..)))
}
pub fn null_vector(cx: &mut Cx, a: &[Expr]) -> R {
    let v: Vec<Expr> = (0..a[0].len()).filter_map(|k| a[0].at(k)).collect();
    if !a[0].is_list() || !(2..=12).contains(&v.len()) { return cx.refuse(No::Input, "This wants a list of 2 to 12 numbers") }
    let (mut x, mut p) = (vec![], 60);
    for e in &v { match digits(cx, e, 60)? { Some((r, d)) => { p = p.min(d); x.push(r) } None => return cx.refuse(No::Input, say!("{e} is not a real number that can be worked out", e = e.clone())) } }
    let big = x.iter().map(|x| x.abs().to_f64()).fold(1.0, f64::max).log10().ceil() as u32;
    let Some(r) = relation(cx, &x, p.saturating_sub(big))? else { return cx.refuse(No::Undefined, say!("No small whole numbers were found with which these add up to 0. The {p} digits that are known rule out only small ones", p = Expr::from(p as i64))) };
    let sum = Expr::call("Plus", r.iter().zip(&v).map(|(n, x)| Expr::call("Times", vec![Expr::int(n.clone()), x.clone()])).collect());
    if exact(&a[0]) && cx.quietly(&Expr::call("Simplify", vec![sum]), 20_000_000)?.is_some_and(|z| z.is_int(0)) { cx.note("The sum of the products is exactly 0") }
    else { cx.rests_on(Basis::Sampled); cx.note(say!("A guess from {p} digits: the sum of the products is 0 as far as they show, which is no proof", p = Expr::from(p as i64))) }
    done(row(&r))
}
fn poly(cx: &mut Cx, e: &Expr, n: usize) -> R<(Row, u32)> {
    let Some((x, p)) = digits(cx, e, 60)? else { return cx.refuse(No::Input, say!("{e} is not a real number that can be worked out", e = e.clone())) };
    // The lowest degree that fits, so that no factor comes along
    for k in 1..=n {
        let v: Vec<Rat> = (0..=k as i64).map(|j| x.pow(j)).collect();
        let big = (x.abs().to_f64().max(1.0).log10() * k as f64).ceil() as u32;
        if let Some(r) = relation(cx, &v, p.saturating_sub(big))? { if !r[k].is_zero() { return Ok((if r[k].is_neg() { r.iter().map(|x| -x).collect() } else { r }, p)) } }
    }
    cx.refuse(No::Undefined, say!("No polynomial up to degree {n} with small whole coefficients was found for this number with {p} digits. More digits may help", n = Expr::from(n as i64), p = Expr::from(p as i64)))
}
fn degree(cx: &mut Cx, e: &Expr) -> R<usize> {
    match e.as_i64() { Some(n @ 1..=12) => Ok(n as usize), _ => cx.refuse(No::Input, "The highest degree is a whole number from 1 to 12") }
}
pub fn polynomial(cx: &mut Cx, a: &[Expr]) -> R {
    let n = degree(cx, &a[1])?;
    let (r, p) = poly(cx, &a[0], n)?;
    cx.rests_on(Basis::Sampled);
    cx.note(say!("A guess from {p} digits: this is the simplest polynomial with whole coefficients that is 0 there as far as they show", p = Expr::from(p as i64)));
    let x = Expr::sym("x");
    ask(cx, "pp", &[("pp", &Expr::call("Plus", r.iter().enumerate().map(|(k, c)| Expr::call("Times", vec![Expr::int(c.clone()), Expr::call("Power", vec![x.clone(), Expr::from(k as i64)])])).collect()))]).and_then(done)
}
pub fn root_approximant(cx: &mut Cx, a: &[Expr]) -> R {
    let n = degree(cx, &a[1])?;
    let (r, p) = poly(cx, &a[0], n)?;
    cx.rests_on(Basis::Sampled);
    cx.note(say!("A guess from {p} digits: a root of a polynomial with small whole coefficients that agrees with all of them", p = Expr::from(p as i64)));
    if r.len() == 2 { return done(Expr::rat(Rat::new(-&r[0], r[1].clone()))) }
    let c: Vec<Expr> = r.iter().map(|c| Expr::int(c.clone())).collect();
    if r.len() == 3 {
        // The root on the side of the middle where the number lies
        let x = digits(cx, &a[0], 40)?.map_or(Rat::zero(), |x| x.0);
        let up = &(&x * &Rat::from(&r[2] * &i(2))) + &Rat::from(r[1].clone()) > Rat::zero();
        return ask(cx, "Simplify[(ss Sqrt[bb^2 - 4 aa cc] - bb)/(2 aa)]", &[("ss", &Expr::from(if up { 1 } else { -1 })), ("aa", &c[2]), ("bb", &c[1]), ("cc", &c[0])]).and_then(done);
    }
    let x = Expr::sym("x");
    let f = Expr::call("Plus", c.iter().enumerate().filter(|(_, c)| !c.is_int(0)).map(|(k, c)| match k { 0 => c.clone(), 1 => Expr::call("Times", vec![c.clone(), x.clone()]), _ => Expr::call("Times", vec![c.clone(), Expr::call("Power", vec![x.clone(), Expr::from(k as i64)])]) }).collect());
    let f = ask(cx, "ff", &[("ff", &f)])?;
    let v = ask(cx, "Solve[ff == 0, xx, Reals]", &[("ff", &f), ("xx", &x)])?;
    let want = digits(cx, &a[0], 15)?.map_or(0.0, |x| x.0.to_f64());
    let all: Vec<Expr> = (0..v.len()).filter_map(|k| Some(v.at(k)?.at(0)?.args_of("Rule")?[1].clone())).collect();
    // Root[f, k] is the k-th real root from below
    let mut y: Vec<f64> = vec![];
    for e in all { if let Some((v, _)) = digits(cx, &e, 15)? { y.push(v.to_f64()) } }
    y.sort_by(f64::total_cmp);
    match (0..y.len()).min_by(|p, q| (y[*p] - want).abs().total_cmp(&(y[*q] - want).abs())) {
        Some(k) => ask(cx, "Root[Function[ff], kk]", &[("ff", &f.subst_raw(&x, &Expr::call("Slot", vec![Expr::from(1)]))), ("kk", &Expr::from(k as i64 + 1))]).and_then(done),
        None => cx.refuse(No::Unsupported, "A polynomial was found and its root could not be written down; GuessPolynomial shows the polynomial"),
    }
}
