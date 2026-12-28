//! Elliptic curves y^2 + a1 x y + a3 y = x^3 + a2 x^2 + a4 x + a6 with whole coefficients: points over Q and modulo a prime.
use crate::field::{group, shape};
use crate::tool::*;
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;
use quod_num::{prime, Int, Rat};

/// The five coefficients, a1, a2, a3, a4, a6
#[derive(Clone)]
pub struct Curve(pub [Int; 5]);
/// `None` is the point at infinity
type Point = Option<(Rat, Rat)>;

pub fn coefficients(e: &Expr) -> Option<Curve> {
    let v = &e.args_of("EllipticCurve")?.first()?;
    let c: Vec<Int> = (0..if v.is_list() { v.len() } else { 0 }).map(|k| v.at(k)?.as_int().cloned()).collect::<Option<_>>()?;
    match c.as_slice() { [a, b] => Some(Curve([Int::ZERO, Int::ZERO, Int::ZERO, a.clone(), b.clone()])), [a, b, c, d, e] => Some(Curve([a.clone(), b.clone(), c.clone(), d.clone(), e.clone()])), _ => None }
}
/// One that crosses itself is let in, so that the answer can say what is wrong with it.
pub fn is_curve(e: &Expr) -> bool {
    e.args_of("EllipticCurve").is_some_and(|a| a.len() == 1) && coefficients(e).is_some()
}
pub fn is_smooth(e: &Expr) -> bool {
    coefficients(e).is_some_and(|c| !c.disc().is_zero())
}
pub fn said(e: &Expr) -> String {
    coefficients(e).map_or(e.to_string(), |c| c.text())
}
impl Curve {
    fn b(&self) -> [Int; 4] {
        let [a1, a2, a3, a4, a6] = &self.0;
        let (n2, n4) = (i(2), i(4));
        let b8 = &(&(&(&(a1 * a1) * a6) + &(&n4 * &(a2 * a6))) - &(&(a1 * a3) * a4)) + &(&(a2 * &(a3 * a3)) - &(a4 * a4));
        [&(a1 * a1) + &(&n4 * a2), &(&n2 * a4) + &(a1 * a3), &(a3 * a3) + &(&n4 * a6), b8]
    }
    fn c4(&self) -> Int {
        let [b2, b4, ..] = self.b();
        &(&b2 * &b2) - &(&i(24) * &b4)
    }
    fn c6(&self) -> Int {
        let [b2, b4, b6, _] = self.b();
        &(&(&i(36) * &(&b2 * &b4)) - &b2.pow(3)) - &(&i(216) * &b6)
    }
    pub fn disc(&self) -> Int {
        let [b2, b4, b6, b8] = self.b();
        &(&(&i(9) * &(&(&b2 * &b4) * &b6)) - &(&(&b2 * &b2) * &b8)) - &(&(&i(8) * &b4.pow(3)) + &(&i(27) * &(&b6 * &b6)))
    }
    pub fn text(&self) -> String {
        let [a1, a2, a3, a4, a6] = &self.0;
        format!("{} = {}", terms(&[(Int::ONE, "y^2"), (a1.clone(), "x y"), (a3.clone(), "y")]), terms(&[(Int::ONE, "x^3"), (a2.clone(), "x^2"), (a4.clone(), "x"), (a6.clone(), "")]))
    }
    fn rats(&self) -> [Rat; 5] {
        self.0.clone().map(Rat::from)
    }
    fn on(&self, p: &Point) -> bool {
        let Some((x, y)) = p else { return true };
        let [a1, a2, a3, a4, a6] = self.rats();
        &(&(y * y) + &(&(&a1 * x) * y)) + &(&a3 * y) == &(&(&(&(x + &a2) * x) + &a4) * x) + &a6
    }
    fn neg(&self, p: &Point) -> Point {
        let [a1, _, a3, ..] = self.rats();
        p.as_ref().map(|(x, y)| (x.clone(), &(-y) - &(&(&a1 * x) + &a3)))
    }
    /// The line through both points, or the tangent, meets the curve a third time; the sum is opposite to that
    fn add(&self, p: &Point, q: &Point) -> Point {
        let (Some((x, y)), Some((u, v))) = (p, q) else { return if p.is_none() { q.clone() } else { p.clone() } };
        let [a1, a2, a3, a4, _] = self.rats();
        let m = if x == u {
            if self.neg(p) == *q { return None }
            let two = Rat::frac(2, 1);
            &(&(&(&(&Rat::frac(3, 1) * &(x * x)) + &(&(&two * &a2) * x)) + &a4) - &(&a1 * y)) / &(&(&(&two * y) + &(&a1 * x)) + &a3)
        } else { &(v - y) / &(u - x) };
        let r = &(&(&(&(&m * &m) + &(&a1 * &m)) - &a2) - x) - u;
        let s = &(&(&m * &(x - &r)) - y) - &(&(&a1 * &r) + &a3);
        Some((r, s))
    }
    fn times(&self, cx: &mut Cx, n: &Int, p: &Point) -> R<Point> {
        let (mut out, mut q) = (None, if n.is_neg() { self.neg(p) } else { p.clone() });
        let n = n.abs();
        for k in 0..n.bits() {
            cx.spend(200 + q.as_ref().map_or(0, |q| q.0.num().bits()) as u64)?;
            if n.bit(k) { out = self.add(&out, &q) }
            if k + 1 < n.bits() { q = self.add(&q, &q) }
        }
        Ok(out)
    }
    /// How often a point has to be added to itself to give O; by Mazur never more than 12 times, or it never happens
    fn order(&self, p: &Point) -> Option<u64> {
        let mut q = p.clone();
        for n in 1..=12 { if q.is_none() { return Some(n) } q = self.add(&q, p) }
        None
    }
    /// The points with this x
    fn lift(&self, x: &Rat) -> Option<(Rat, Rat)> {
        let [a1, a2, a3, a4, a6] = self.rats();
        let l = &(&a1 * x) + &a3;
        let r = &(&(&(&(x + &a2) * x) + &a4) * x) + &a6;
        let d = rational_root(&(&(&l * &l) + &(&Rat::frac(4, 1) * &r)))?;
        Some((x.clone(), &(&d - &l) * &Rat::frac(1, 2)))
    }
}
pub fn point(e: &Expr) -> Option<Point> {
    if e.as_str() == Some("O") { return Some(None) }
    if !e.is_list() || e.len() != 2 { return None }
    Some(Some((e.at(0)?.as_rat()?, e.at(1)?.as_rat()?)))
}
pub fn is_point(e: &Expr) -> bool {
    point(e).is_some()
}
pub fn said_point(e: &Expr) -> String {
    point(e).map_or(e.to_string(), |p| ptext(&p))
}
fn ptext(p: &Point) -> String {
    p.as_ref().map_or("O, the point at infinity".into(), |(x, y)| format!("({x}, {y})"))
}
fn pexpr(p: &Point) -> Expr {
    p.as_ref().map_or(s("O"), |(x, y)| Expr::list(vec![Expr::rat(x.clone()), Expr::rat(y.clone())]))
}
fn open(cx: &mut Cx, e: &Expr) -> R<Curve> {
    match coefficients(e) {
        Some(c) if !c.disc().is_zero() => Ok(c),
        Some(c) => cx.refuse(No::Undefined, say!("{c} is no elliptic curve: it crosses itself or has a corner, because its discriminant is 0", c = c.text())),
        None => cx.refuse(No::Input, "An elliptic curve is given by two whole numbers for y^2 = x^3 + a x + b, or by five: a1, a2, a3, a4, a6"),
    }
}
/// All points with whole x up to `most` and whole y. `None` if the coefficients are too long for it.
pub fn whole_points(cx: &mut Cx, e: &Expr, most: i64) -> R<Option<Vec<(Int, Int)>>> {
    let c = open(cx, e)?;
    let Some([a1, a2, a3, a4, a6]) = c.0.iter().map(|x| x.to_i64().filter(|n| n.abs() < 1_000_000_000_000).map(i128::from)).collect::<Option<Vec<_>>>().and_then(|v| <[i128; 5]>::try_from(v).ok()) else { return Ok(None) };
    // Left of -(1 + |a| + ...) the cubic below the root is negative
    let size = 1 + a1 * a1 + 4 * a2.abs() + 2 * (a1 * a3).abs() + 4 * a4.abs() + a3 * a3 + 4 * a6.abs();
    if size > 10_000_000 { return Ok(None) }
    cx.spend((size + most as i128) as u64 * 10)?;
    let mut out = vec![];
    for x in -size..=most as i128 {
        let l = a1 * x + a3;
        let d = l * l + 4 * (((x + a2) * x + a4) * x + a6);
        if d < 0 || !matches!(d & 15, 0 | 1 | 4 | 9) { continue }
        let r = (d as f64).sqrt() as i128;
        let Some(r) = (r - 2..=r + 2).find(|r| r * r == d) else { continue };
        for y in if r == 0 { vec![-l / 2] } else { vec![(-l - r) / 2, (-l + r) / 2] } { out.push((i(x as i64), i(y as i64))) }
    }
    Ok(Some(out))
}
fn located(cx: &mut Cx, c: &Curve, e: &Expr) -> R<Point> {
    let p = point(e).unwrap_or(None);
    if c.on(&p) { Ok(p) } else { cx.refuse(No::Input, say!("The point {p} is not on the curve {c}", p = ptext(&p), c = c.text())) }
}

// ---------- over Q ----------
/// EllipticCurve[{-1, 1}] in full
pub fn made(cx: &mut Cx, a: &[Expr]) -> R {
    let c = open(cx, &Expr::call("EllipticCurve", vec![a[0].clone()]))?;
    done(Expr::call("EllipticCurve", vec![Expr::list(c.0.into_iter().map(Expr::int).collect())]))
}
pub fn discriminant(cx: &mut Cx, a: &[Expr]) -> R {
    let c = open(cx, &a[0])?;
    cx.note("With the factor 16 in it: for y^2 = x^3 + a x + b it is -16 (4 a^3 + 27 b^2)");
    done(Expr::int(c.disc()))
}
pub fn j(cx: &mut Cx, a: &[Expr]) -> R {
    let c = open(cx, &a[0])?;
    done(Expr::rat(Rat::new(c.c4().pow(3), c.disc())))
}
pub fn add(cx: &mut Cx, a: &[Expr]) -> R {
    let c = open(cx, &a[0])?;
    let (p, q) = (located(cx, &c, &a[1])?, located(cx, &c, &a[2])?);
    let r = c.add(&p, &q);
    cx.note(match (&p, &q, &r) { (None, ..) | (_, None, _) => "O, the point at infinity, is the zero of this addition", (_, _, None) => "The line through both is vertical, so the sum is O, the point at infinity", _ if p == q => "The tangent at the point meets the curve once more, and the sum is the mirror image of that point", _ => "The line through both points meets the curve once more, and the sum is the mirror image of that point" });
    done(pexpr(&r))
}
pub fn multiple(cx: &mut Cx, a: &[Expr]) -> R {
    let c = open(cx, &a[0])?;
    let p = located(cx, &c, &a[2])?;
    let Some(n) = a[1].as_int().filter(|n| n.bits() <= 10 || c.order(&p).is_some()).cloned() else { return cx.refuse(No::Unsupported, "The coordinates of a multiple of this point grow with the square of the factor; it is worked out up to 1,000") };
    let r = c.times(cx, &n, &p)?;
    done(pexpr(&r))
}
pub fn point_order(cx: &mut Cx, a: &[Expr]) -> R {
    let c = open(cx, &a[0])?;
    let p = located(cx, &c, &a[1])?;
    match c.order(&p) {
        Some(n) => done(Expr::from(n as i64)),
        None => { cx.note("By a theorem of Mazur a point that does not come back within 12 steps never does"); cx.source(std::sync::Arc::new(quod_expr::Source::new("B. Mazur, Modular curves and the Eisenstein ideal (1977)", "which orders a point with fractions for its coordinates can have"))); done(Expr::sym("Infinity")) }
    }
}
/// The whole x with x^3 + a x + b = 0
fn cubic(a: &Int, b: &Int) -> Vec<Int> {
    let f = |x: &Int| &(&(&(x * x) + a) * x) + b;
    let most = &(&a.abs().root(2) + &b.abs().root(3)) + &i(3);
    // Between the turning points the values only rise or only fall
    let turn = if a.is_neg() { a.abs().divrem(&i(3)).0.root(2) } else { Int::ZERO };
    let ends = [-&(&most * &i(2)), -&(&turn + &Int::ONE), -&turn, turn.clone(), &turn + &Int::ONE, &most * &i(2)];
    let mut out: Vec<Int> = ends.iter().filter(|x| f(x).is_zero()).cloned().collect();
    for w in ends.windows(2) {
        let (mut lo, mut hi) = (w[0].clone(), w[1].clone());
        let up = f(&hi) > f(&lo);
        while &hi - &lo > Int::ONE {
            let m = (&lo + &hi).div_floor(&i(2)).0;
            let v = f(&m);
            if v.is_zero() { out.push(m); break }
            if v.is_neg() == up { lo = m } else { hi = m }
        }
    }
    out.sort();
    out.dedup();
    out
}
/// All points that come back to O, by Nagell and Lutz: on Y^2 = X^3 - 27 c4 X - 54 c6 they are whole and Y^2 divides
/// 4 A^3 + 27 B^2, or Y = 0.
fn torsion(cx: &mut Cx, c: &Curve) -> R<Vec<Point>> {
    let (a, b) = (&i(-27) * &c.c4(), &i(-54) * &c.c6());
    let d = &(&i(4) * &a.pow(3)) + &(&i(27) * &(&b * &b));
    let mut ys = vec![Int::ONE];
    for (p, e) in primes(cx, &d)? { ys = (0..=e / 2).flat_map(|k| ys.iter().map(|y| y * &p.pow(k as u64)).collect::<Vec<_>>()).collect() }
    ys.push(Int::ZERO);
    cx.spend(ys.len() as u64 * 2000 * (d.bits() as u64 / 64 + 1))?;
    let b2 = Rat::from(c.b()[0].clone());
    let [a1, _, a3, ..] = c.rats();
    let mut out: Vec<Point> = vec![None];
    for y in ys {
        for x in cubic(&a, &(&b - &(&y * &y))) {
            // x = (X - 3 b2)/36, 2 y + a1 x + a3 = Y/108
            let x = &(&Rat::from(x) - &(&Rat::frac(3, 1) * &b2)) / &Rat::frac(36, 1);
            for y in [y.clone(), -&y] {
                let y = &(&(&Rat::from(y) / &Rat::frac(108, 1)) - &(&(&a1 * &x) + &a3)) * &Rat::frac(1, 2);
                let p = Some((x.clone(), y));
                if !out.contains(&p) && c.on(&p) && c.order(&p).is_some() { out.push(p) }
            }
        }
    }
    Ok(out)
}
fn torsion_shape(c: &Curve, t: &[Point]) -> Vec<u64> {
    shape(&t.iter().map(|p| c.order(p).unwrap_or(1)).collect::<Vec<_>>())
}
pub fn torsion_group(cx: &mut Cx, a: &[Expr]) -> R {
    let c = open(cx, &a[0])?;
    let t = torsion(cx, &c)?;
    let v = torsion_shape(&c, &t);
    let says = if t.len() == 1 { format!("On {} only O, the point at infinity, comes back to O when it is added to itself", c.text()) } else { format!("On {} there are {} points that come back to O when they are added to themselves often enough: {}", c.text(), t.len(), group(&v)) };
    findings("EllipticTorsion", a, says, vec![("Number of points", Expr::from(t.len() as i64)), ("Points", Expr::list(t.iter().map(pexpr).collect()))])
}
/// Points with small numbers in them: x = m/d^2, all |m| up to `most` and d up to 6 (in a draft fewer)
fn search(cx: &mut Cx, c: &Curve, most: i64) -> R<Vec<(Rat, Rat)>> {
    let mut out = vec![];
    for d in 1..=6i64 {
        cx.spend(most as u64 * 40)?;
        for m in -most..=most { if i(m).gcd(&i(d)).is_one() { if let Some(p) = c.lift(&Rat::frac(m, d * d)) { out.push(p) } } }
    }
    Ok(out)
}
fn height(p: &(Rat, Rat)) -> Int {
    p.0.num().abs().max(p.0.den().clone())
}
pub fn points(cx: &mut Cx, a: &[Expr]) -> R {
    let c = open(cx, &a[0])?;
    let Some(most) = a[1].as_i64().filter(|n| (1..=100_000).contains(n)) else { return cx.refuse(No::Input, "How far to look is a whole number from 1 to 100,000") };
    let mut v = vec![];
    for p in search(cx, &c, most)? { let q = c.neg(&Some(p.clone())); if q != Some(p.clone()) { v.extend(q) } v.push(p) }
    v.sort_by(|a, b| height(a).cmp(&height(b)).then(a.0.cmp(&b.0)).then(b.1.cmp(&a.1)));
    cx.incomplete();
    cx.note(say!("All points were looked for whose x is a fraction with a top up to {most} and a square up to 36 below. There can be more with longer numbers, besides O, the point at infinity", most = Expr::from(most)));
    let n = v.len();
    if n > 200 { cx.note(say!("These are the first 200 of {n}", n = Expr::from(n as i64))) }
    done(Expr::list(v.into_iter().take(200).map(|p| pexpr(&Some(p))).collect()))
}

// ---------- the rank ----------
fn rank2(mut m: Vec<u128>) -> usize {
    let mut r = 0;
    while let Some(p) = m.pop() { if p != 0 { r += 1; let low = p & p.wrapping_neg(); for x in &mut m { if *x & low != 0 { *x ^= p } } } }
    r
}
/// Points that are independent modulo doubles. If r is a root of the cubic modulo p, "is x - r a square modulo p" respects
/// sums, so different answers for enough p show independence; this is a proof.
fn independent(cx: &mut Cx, c: &Curve, pts: &[(Rat, Rat)]) -> R<(usize, Vec<(Rat, Rat)>)> {
    let [b2, b4, b6, _] = c.b();
    let d = c.disc();
    let mut tests: Vec<(u64, u64)> = vec![];
    let mut p = 5u64;
    while tests.len() < 120 && p < 4000 {
        p += 2;
        if prime::is_prime(&i(p as i64)) != Some(true) || rem(&d, &i(p as i64)).is_zero() { continue }
        cx.spend(p * 6)?;
        let m = |n: &Int| rem(n, &i(p as i64)).to_u64().unwrap_or(0);
        let (b2, b4, b6) = (m(&b2), m(&b4), m(&b6));
        for r in 0..p { if (((4 * r % p + b2) * r % p + 2 * b4) % p * r + b6).is_multiple_of(p) { tests.push((p, r)) } }
    }
    tests.truncate(120);
    let mut kept = vec![];
    let mut rows: Vec<u128> = vec![];
    for q in pts {
        cx.spend(tests.len() as u64 * 200)?;
        // x - r = (m - r d^2)/d^2, and d^2 is a square already. Where it is 0 the other two roots decide: the product over all
        // three is a square, and that over the other two is the slope there
        let row: Vec<bool> = tests.iter().map(|(p, r)| {
            let (pp, r) = (i(*p as i64), i(*r as i64));
            let t = rem(&(q.0.num() - &(&r * q.0.den())), &pp);
            let t = if t.is_zero() { rem(&(&(&(&i(12) * &(&r * &r)) + &(&(&i(2) * &b2) * &r)) + &(&i(2) * &b4)), &pp) } else { t };
            !t.modpow(&i((*p as i64 - 1) / 2), &pp).is_one()
        }).collect();
        let row = row.iter().enumerate().fold(0u128, |s, (k, b)| s | (*b as u128) << k);
        let mut all = rows.clone();
        all.push(row);
        if rank2(all) > rows.len() { rows.push(row); kept.push(q.clone()) }
    }
    Ok((rows.len(), kept))
}
/// Can N^2 = a M^4 + b M^2 e^2 + c e^4 have a solution among the p-adic numbers? `false` only if it is excluded modulo a power
/// of p, so a bound that rests on it stays a bound.
fn local(cx: &mut Cx, a: &Int, b: &Int, c: &Int, p: &Int) -> R<bool> {
    let Some(small) = p.to_i64().filter(|p| *p < 2000) else { return Ok(true) };
    let k = if small == 2 { 3 } else { 1 };
    for (a, c, deep) in [(a, c, false), (c, a, true)] {
        let g = |x: &Int| { let q = x * x; &(&(&(a * &q) + b) * &q) + c };
        // The places x + p^n t that may still give a square
        let mut open = if deep { vec![(Int::ZERO, 1u32)] } else { vec![(Int::ZERO, 0)] };
        while let Some((x, n)) = open.pop() {
            cx.spend(60)?;
            let mut v = g(&x);
            let mut e = 0;
            while e < n && rem(&v, p).is_zero() { v = v.divrem(p).0; e += 1 }
            if e < n {
                // Known modulo p^(n - e) from here on: a square needs an even power, and a square unit behind it
                if e % 2 == 1 { continue }
                let unit = if small == 2 { let m = 1i64 << (n - e).min(3); rem(&v, &i(m)).to_i64() == Some(1 % m) } else { v.modpow(&i((small - 1) / 2), p).is_one() };
                if !unit { continue }
                if n - e >= k { return Ok(true) }
            }
            if n >= 14 || open.len() > 4000 { return Ok(true) }
            let step = p.pow(n as u64);
            for t in 0..small { open.push((&x + &(&step * &i(t)), n + 1)) }
        }
    }
    Ok(false)
}
/// For y^2 = x (x^2 + a x + b): how many of the classes d that divide b can come from points, as an exponent of 2: those that
/// were met by one, and those that nothing excludes. Descent by a 2-isogeny, Silverman and Tate, III.6.
fn half(cx: &mut Cx, a: &Int, b: &Int, bad: &[Int], seen: &[Int]) -> R<(usize, usize)> {
    let p: Vec<Int> = [i(-1)].into_iter().chain(primes(cx, b)?.into_iter().map(|p| p.0)).collect();
    if p.len() > 14 { return cx.refuse(No::Unsupported, "Too many primes divide the coefficients of this curve for the search that is made here") }
    let bits = |n: &Int| p.iter().enumerate().fold(0u128, |s, (k, q)| if k == 0 { s | n.is_neg() as u128 } else { let (mut m, mut e) = (n.clone(), 0); loop { let (d, r) = m.divrem(q); if !r.is_zero() { break } m = d; e ^= 1 } s | (e as u128) << k });
    let (mut met, mut may) = (vec![bits(b)], 0u64);
    met.extend(seen.iter().map(&bits));
    for mask in 0u32..1 << p.len() {
        let d = p.iter().enumerate().filter(|(k, _)| mask >> k & 1 == 1).fold(Int::ONE, |s, (_, q)| &s * q);
        let c = b.divrem(&d).0;
        // Over the real numbers: some value of d M^4 + a M^2 e^2 + (b/d) e^4 has to be positive
        if d.is_neg() && c.is_neg() && (!(a > &Int::ZERO) || (&(a * a) - &(&i(4) * b)).is_neg()) { continue }
        let mut ok = true;
        for q in bad { if !local(cx, &d, a, &c, q)? { ok = false; break } }
        if !ok { continue }
        may += 1;
        // A small solution of the quartic is a point of the class, unless sums of points met already give one
        let known = |met: &[u128], more: Option<u128>| rank2(met.iter().copied().chain(more).collect());
        if known(&met, Some(bits(&d))) == known(&met, None) { continue }
        cx.spend(200_000)?;
        'find: for m in 0..=40i64 { for e in 0..=40i64 {
            if (m, e) == (0, 0) || i(m).gcd(&i(e)) != Int::ONE { continue }
            let (u, v) = (i(m * m), i(e * e));
            if root(&(&(&(&(&d * &u) + &(a * &v)) * &u) + &(&(&c * &v) * &v))).is_some() { met.push(bits(&d)); break 'find }
        } }
    }
    Ok((rank2(met), may.ilog2() as usize))
}
struct Rank { low: usize, high: Option<usize>, points: Vec<(Rat, Rat)> }
fn rank(cx: &mut Cx, c: &Curve) -> R<Rank> {
    let t = torsion(cx, c)?;
    let two = t.iter().filter(|p| matches!(c.order(p), Some(1 | 2))).count().ilog2() as usize;
    let mut found = search(cx, c, 3000)?;
    found.sort_by_key(height);
    found.truncate(300);
    // Points of finite order come first, so that those behind them are really new
    let all: Vec<(Rat, Rat)> = t.iter().flatten().cloned().chain(found.into_iter().filter(|p| c.order(&Some(p.clone())).is_none())).collect();
    let (k, kept) = independent(cx, c, &all)?;
    let free: Vec<(Rat, Rat)> = kept.into_iter().filter(|p| c.order(&Some(p.clone())).is_none()).collect();
    let mut low = k.saturating_sub(two).max(!free.is_empty() as usize);
    let mut high = None;
    // With a point of order 2 at (e, .): y^2 = x (x^2 + a x + b) and the curve with -2 a and a^2 - 4 b
    if let Some((x, _)) = t.iter().find(|p| c.order(p) == Some(2)).cloned().flatten() {
        let [b2, b4, ..] = c.b();
        // X = 4 x solves X^3 + b2 X^2 + 8 b4 X + 16 b6
        let e = (&x * &Rat::frac(4, 1)).floor();
        let a = &(&i(3) * &e) + &b2;
        let b = &(&(&i(3) * &(&e * &e)) + &(&(&i(2) * &b2) * &e)) + &(&i(8) * &b4);
        let (a2, bb) = (&i(-2) * &a, &(&a * &a) - &(&i(4) * &b));
        let mut bad: Vec<Int> = vec![i(2)];
        for n in [&b, &bb] { for (p, _) in primes(cx, n)? { if !bad.contains(&p) { bad.push(p) } } }
        let seen: Vec<Int> = all.iter().filter_map(|p| { let x = &(&p.0 * &Rat::frac(4, 1)) - &Rat::from(e.clone()); (!x.is_zero()).then(|| x.num() * x.den()) }).collect();
        let one = half(cx, &a, &b, &bad, &seen)?;
        let other = half(cx, &a2, &bb, &bad, &[])?;
        low = low.max((one.0 + other.0).saturating_sub(2));
        high = Some((one.1 + other.1).saturating_sub(2));
    }
    Ok(Rank { low, high, points: free })
}
pub fn rank_bounds(cx: &mut Cx, a: &[Expr]) -> R {
    let c = open(cx, &a[0])?;
    let r = rank(cx, &c)?;
    let text = c.text();
    let says = match r.high {
        Some(h) if h == r.low => format!("The rank of {text} is {h}: the lower and the upper bound meet"),
        Some(h) => format!("The rank of {text} lies between {} and {h}. Which it is was not settled", r.low),
        None if r.low == 0 => format!("No point of infinite order was found on {text}, and no upper bound for the rank is known here: it may be 0 and need not be"),
        None => format!("The rank of {text} is at least {}. An upper bound is not known here", r.low),
    };
    let mut rest = vec![("At least", Expr::from(r.low as i64)), ("At most", r.high.map_or(s("not known"), |h| Expr::from(h as i64)))];
    rest.push(("Why at least", s(if r.points.is_empty() { if r.low == 0 { "A rank is never below 0".into() } else { "Classes of points that were met while the curve was taken to a neighbour and back".to_string() } } else { format!("{}: {}", if r.points.len() == 1 { "This point has infinitely many multiples" } else { "These points have infinitely many multiples and are independent of each other" }, listed(&r.points.iter().take(r.low.max(1)).map(|p| ptext(&Some(p.clone()))).collect::<Vec<_>>())) })));
    rest.push(("Why at most", s(if r.high.is_some() { "The curve has a point of order 2. Counted were the classes that no prime and no sign excludes (descent by a 2-isogeny)" } else { "A bound from above is worked out only for curves with a point of order 2, and this one has none" })));
    findings("EllipticRankBounds", a, says, rest)
}
pub fn facts(cx: &mut Cx, a: &[Expr]) -> R {
    let c = open(cx, &a[0])?;
    let d = c.disc();
    let t = torsion(cx, &c)?;
    let v = torsion_shape(&c, &t);
    let p = primes(cx, &d)?;
    let pts: Vec<String> = search(cx, &c, 1000)?.iter().filter(|p| p.0.is_int() && p.1.is_int()).take(6).flat_map(|p| { let q = c.neg(&Some(p.clone())); [Some(p.clone())].into_iter().chain((q != Some(p.clone())).then_some(q)) }).map(|p| ptext(&p)).collect();
    let mut rest = vec![("Discriminant", Expr::int(d.clone())), ("j-invariant", Expr::rat(Rat::new(c.c4().pow(3), d.clone()))), ("Primes where it may be singular", Expr::list(p.into_iter().map(|p| Expr::int(p.0)).collect())), ("Points of finite order", s(format!("{}: {}", t.len(), group(&v))))];
    rest.push(("Points with whole numbers", s(if pts.is_empty() { "none with x from -1,000 to 1,000".into() } else { format!("{}{}", pts.join(", "), if pts.len() > 10 { " and so on" } else { "" }) })));
    findings("EllipticCurveFacts", a, format!("{} is an elliptic curve, in {} over the real numbers", c.text(), if d.is_neg() { "one piece" } else { "two pieces" }), rest)
}

// ---------- modulo a prime ----------
fn prime_of(cx: &mut Cx, e: &Expr, most: i64) -> R<i64> {
    let n = e.as_int().cloned().unwrap_or_default();
    if prime::is_prime(&n) != Some(true) { return cx.refuse(No::Input, say!("{n} is no prime number. Modulo such a number not everything can be divided by, so points do not add up", n = Expr::int(n))) }
    match n.to_i64().filter(|p| *p <= most) { Some(p) => Ok(p), None => cx.refuse(No::Unsupported, say!("This is worked out for primes up to {most}", most = Expr::from(most))) }
}
/// Points with coordinates modulo p; `None` is O. All in 128 bits.
type Small = Option<(i64, i64)>;
struct Mod { p: i64, a: [i64; 5] }
impl Mod {
    fn new(c: &Curve, p: i64) -> Mod {
        Mod { p, a: c.0.clone().map(|x| rem(&x, &i(p)).to_i64().unwrap_or(0)) }
    }
    fn m(&self, n: i128) -> i64 {
        n.rem_euclid(self.p as i128) as i64
    }
    fn mul(&self, a: i64, b: i64) -> i64 {
        self.m(a as i128 * b as i128)
    }
    fn inv(&self, a: i64) -> i64 {
        let (mut r, mut s, mut u, mut v) = (self.p, a, 0i128, 1i128);
        while s != 0 { let q = r / s; (r, s) = (s, r - q * s); (u, v) = (v, u - q as i128 * v) }
        self.m(u)
    }
    fn right(&self, x: i64) -> i64 {
        let [_, a2, _, a4, a6] = self.a;
        self.m(self.mul(self.m(self.mul(self.m(x as i128 + a2 as i128), x) as i128 + a4 as i128), x) as i128 + a6 as i128)
    }
    fn left(&self, x: i64, y: i64) -> i64 {
        self.mul(y, self.m(y as i128 + self.mul(self.a[0], x) as i128 + self.a[2] as i128))
    }
    fn neg(&self, p: Small) -> Small {
        p.map(|(x, y)| (x, self.m(-(y as i128) - self.mul(self.a[0], x) as i128 - self.a[2] as i128)))
    }
    fn add(&self, p: Small, q: Small) -> Small {
        let (Some((x, y)), Some((u, v))) = (p, q) else { return p.or(q) };
        let [a1, a2, a3, a4, _] = self.a.map(|x| x as i128);
        let (top, low) = if x == u {
            if self.neg(p) == q { return None }
            (self.m(3 * self.mul(x, x) as i128 + 2 * self.mul(self.a[1], x) as i128 + a4 - self.mul(self.a[0], y) as i128), self.m(2 * y as i128 + self.mul(self.a[0], x) as i128 + a3))
        } else { (self.m(v as i128 - y as i128), self.m(u as i128 - x as i128)) };
        let m = self.mul(top, self.inv(low));
        let r = self.m(self.mul(m, m) as i128 + a1 * m as i128 - a2 - x as i128 - u as i128);
        Some((r, self.m(self.mul(m, self.m(x as i128 - r as i128)) as i128 - y as i128 - self.mul(self.a[0], r) as i128 - a3)))
    }
    fn times(&self, mut n: i64, mut q: Small) -> Small {
        let mut out = None;
        while n > 0 { if n & 1 == 1 { out = self.add(out, q) } q = self.add(q, q); n >>= 1 }
        out
    }
    /// All points but O
    fn points(&self) -> Vec<(i64, i64)> {
        (0..self.p).flat_map(|x| { let r = self.right(x); (0..self.p).filter(move |y| self.left(x, *y) == r).map(move |y| (x, y)) }).collect()
    }
    fn count(&self) -> i64 {
        let p = self.p;
        if p == 2 { return self.points().len() as i64 + 1 }
        // (2 y + a1 x + a3)^2 = (a1 x + a3)^2 + 4 (x^3 + ...): two, one or no y for every x
        let mut square = vec![false; p as usize];
        for y in 0..=p / 2 { square[self.mul(y, y) as usize] = true }
        1 + (0..p).map(|x| { let l = self.m(self.mul(self.a[0], x) as i128 + self.a[2] as i128); let d = self.m(self.mul(l, l) as i128 + 4 * self.right(x) as i128); if d == 0 { 1 } else { 2 * square[d as usize] as i64 } }).sum::<i64>()
    }
}
const NOT_SMOOTH: &str = "Modulo this prime the curve crosses itself or has a corner, so it is no elliptic curve there and its points do not all add up";
fn reduced(cx: &mut Cx, a: &[Expr], most: i64) -> R<(Curve, Mod, bool)> {
    let c = open(cx, &a[0])?;
    let p = prime_of(cx, &a[1], most)?;
    let smooth = !rem(&c.disc(), &i(p)).is_zero();
    let m = Mod::new(&c, p);
    Ok((c, m, smooth))
}
pub fn point_count(cx: &mut Cx, a: &[Expr]) -> R {
    let (c, m, smooth) = reduced(cx, a, 5_000_000)?;
    let _room = cx.room(m.p as u64)?;
    cx.spend(m.p as u64 * 12)?;
    let n = m.count();
    let (text, p) = (c.text(), m.p);
    if !smooth { return findings("EllipticPointCount", a, format!("Modulo {p} the equation {text} has {} solutions, and with the point at infinity {n} points. {NOT_SMOOTH}", n - 1), vec![("Solutions x, y", Expr::from(n - 1)), ("With the point at infinity", Expr::from(n))]) }
    let r = i(4 * p).root(2).to_i64().unwrap_or(0);
    findings("EllipticPointCount", a, format!("Modulo {p} the curve {text} has {n} points: {} pairs x, y and the point at infinity", n - 1), vec![("Points", Expr::from(n)), ("Trace of Frobenius, p + 1 minus the points", Expr::from(p + 1 - n)), ("Bounds of Hasse", s(format!("{} to {}", p + 1 - r, p + 1 + r)))])
}
pub fn points_mod(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, m, smooth) = reduced(cx, a, 1500)?;
    cx.spend((m.p * m.p) as u64 * 6)?;
    if !smooth { cx.note(NOT_SMOOTH) }
    cx.note("The point at infinity, O, belongs to them as well and is not in this list");
    done(Expr::list(m.points().into_iter().map(|(x, y)| Expr::ints(vec![x, y])).collect()))
}
/// The coordinates of a point modulo p, also of one with fractions
fn small(cx: &mut Cx, c: &Curve, m: &Mod, e: &Expr) -> R<Small> {
    let Some((x, y)) = point(e).unwrap_or(None) else { return Ok(None) };
    let p = i(m.p);
    let one = |r: &Rat| (!rem(r.den(), &p).is_zero()).then(|| m.mul(rem(r.num(), &p).to_i64().unwrap_or(0), m.inv(rem(r.den(), &p).to_i64().unwrap_or(1))));
    // A point of the curve over Q whose fractions cannot be read modulo p falls on O
    let (Some(u), Some(v)) = (one(&x), one(&y)) else { return if c.on(&Some((x, y))) { Ok(None) } else { cx.refuse(No::Input, say!("The denominator of this point is a multiple of {p}", p = Expr::int(p))) } };
    if m.left(u, v) != m.right(u) { return cx.refuse(No::Input, say!("The point ({u}, {v}) is not on the curve {c} modulo {p}", u = Expr::from(u), v = Expr::from(v), c = c.text(), p = Expr::int(p))) }
    Ok(Some((u, v)))
}
fn small_expr(p: Small) -> Expr {
    p.map_or(s("O"), |(x, y)| Expr::ints(vec![x, y]))
}
fn smooth(cx: &mut Cx, a: &[Expr]) -> R<(Curve, Mod)> {
    // Behind the curve stands the prime
    let (c, m, smooth) = reduced(cx, a, 1 << 60)?;
    if smooth { Ok((c, m)) } else { cx.refuse(No::Undefined, NOT_SMOOTH) }
}
pub fn add_mod(cx: &mut Cx, a: &[Expr]) -> R {
    let (c, m) = smooth(cx, &[a[0].clone(), a[3].clone()])?;
    let (p, q) = (small(cx, &c, &m, &a[1])?, small(cx, &c, &m, &a[2])?);
    done(small_expr(m.add(p, q)))
}
pub fn multiple_mod(cx: &mut Cx, a: &[Expr]) -> R {
    let (c, m) = smooth(cx, &[a[0].clone(), a[3].clone()])?;
    let p = small(cx, &c, &m, &a[2])?;
    let Some(n) = a[1].as_i64() else { return cx.refuse(No::Unsupported, "The factor may have up to 18 digits here") };
    cx.spend(20_000)?;
    let q = if n < 0 { m.neg(p) } else { p };
    done(small_expr(m.times(n.abs(), q)))
}
/// The order of a point whose multiple n is O
fn order(m: &Mod, p: Small, n: i64, f: &[(Int, u32)]) -> u64 {
    let mut n = n;
    for (q, _) in f { let q = q.to_i64().unwrap_or(1); while n % q == 0 && m.times(n / q, p).is_none() { n /= q } }
    n as u64
}
pub fn order_mod(cx: &mut Cx, a: &[Expr]) -> R {
    let (c, m) = smooth(cx, &[a[0].clone(), a[2].clone()])?;
    let p = small(cx, &c, &m, &a[1])?;
    if m.p > 5_000_000 { return cx.refuse(No::Unsupported, "The points are counted for this, which is done for primes up to 5,000,000") }
    cx.spend(m.p as u64 * 12)?;
    let n = m.count();
    done(Expr::from(order(&m, p, n, &primes(cx, &i(n))?) as i64))
}
pub fn group_mod(cx: &mut Cx, a: &[Expr]) -> R {
    let (c, m, smooth) = reduced(cx, a, 1500)?;
    if !smooth { return cx.refuse(No::Undefined, NOT_SMOOTH) }
    cx.spend((m.p * m.p) as u64 * 6 + m.p as u64 * 4000)?;
    let pts = m.points();
    let n = pts.len() as i64 + 1;
    let f = primes(cx, &i(n))?;
    let orders: Vec<u64> = [1].into_iter().chain(pts.iter().map(|p| order(&m, Some(*p), n, &f))).collect();
    let v = shape(&orders);
    let top = v.first().copied().unwrap_or(1);
    let mut rest = vec![("Points", Expr::from(n)), ("Cyclic parts", Expr::ints(v.iter().map(|x| *x as i64).collect()))];
    if let Some(k) = orders.iter().skip(1).position(|o| *o == top) { rest.push((if v.len() == 1 { "A point whose multiples are all of them" } else { "A point of the largest order" }, Expr::ints(vec![pts[k].0, pts[k].1]))) }
    findings("EllipticGroup", a, format!("Modulo {} the points of {} form a group with {n} elements: {}", m.p, c.text(), group(&v)), rest)
}

// ---------- congruent numbers ----------
/// Is n the area of a right triangle with fractions for its sides? By Tunnell (1983).
pub fn congruent(cx: &mut Cx, a: &[Expr]) -> R {
    let n = a[0].as_int().cloned().unwrap_or_default();
    if n <= Int::ZERO { return cx.refuse(No::Input, "This asks about a whole number from 1 on, the area of a right triangle") }
    let (d, f) = squarefree(cx, &n)?;
    let Some(d) = d.to_i64().filter(|d| *d <= 3_000_000) else { return cx.refuse(No::Unsupported, "This is worked out for numbers up to 3,000,000") };
    if !f.is_one() { cx.note(say!("A triangle with the area {n} is one with the area {d} made {f} times as long", n = Expr::int(n.clone()), d = Expr::from(d), f = Expr::int(f.clone()))) }
    // Solutions of A x^2 + y^2 + C z^2 = m with A = 2 for odd n and 4 for half of an even one, and C = 32 or 8
    let (m, k) = if d % 2 == 0 { (d / 2, 4) } else { (d, 2) };
    let count = |c: i64| -> i64 {
        let mut n = 0;
        let mut z = 0;
        while c * z * z <= m {
            let mut x = 0;
            while c * z * z + k * x * x <= m { if let Some(y) = root(&i(m - c * z * z - k * x * x)) { n += [1, 2][(z > 0) as usize] * [1, 2][(x > 0) as usize] * [1, 2][!y.is_zero() as usize] } x += 1 }
            z += 1;
        }
        n
    };
    cx.spend(m as u64 * 40)?;
    let (s32, s8) = (count(32), count(8));
    let rest = |more: Vec<(&'static str, Expr)>| more.into_iter().chain([("Solutions counted by Tunnell", s(format!("{s32} and {s8}")))]).collect::<Vec<_>>();
    if 2 * s32 != s8 { return findings("CongruentNumberQ", a, format!("No: no right triangle with fractions for all three sides has the area {n}. This is proved"), rest(vec![("Congruent", Expr::bool(false))])) }
    // A triangle from p > q: the legs p^2 - q^2 and 2 p q have the area p q (p^2 - q^2) = d r^2
    let most = cx.fine(1200) as i64;
    cx.spend(most as u64 * most as u64 * 8)?;
    for p in 2..=most { for q in (1 + p % 2..p).step_by(2) {
        let t = p as i128 * q as i128 * (p * p - q * q) as i128;
        if t % d as i128 != 0 { continue }
        let t = t / d as i128;
        // f64 finds the root to within 1, and whole numbers decide
        let r = (t as f64).sqrt().round() as i128;
        if r * r != t { continue }
        let side = |x: i64| &Rat::new(i(x), i(r as i64)) * &Rat::from(f.clone());
        let (mut x, mut y, z) = (side(p * p - q * q), side(2 * p * q), side(p * p + q * q));
        if x > y { std::mem::swap(&mut x, &mut y) }
        return findings("CongruentNumberQ", a, format!("Yes: the right triangle with the sides {x}, {y} and {z} has the area {n}"), rest(vec![("Congruent", Expr::bool(true)), ("Sides", Expr::list([x, y, z].map(Expr::rat).to_vec()))]));
    } }
    cx.supposes("birch-swinnerton-dyer", vec![])?;
    findings("CongruentNumberQ", a, format!("Yes, if the conjecture of Birch and Swinnerton-Dyer holds. No triangle with small numbers was found for the area {n}, so without the conjecture this is open here"), rest(vec![("Congruent", Expr::bool(true))]))
}
pub fn equation(cx: &mut Cx, a: &[Expr]) -> R {
    let c = open(cx, &a[0])?;
    ask(cx, &c.text().replacen(" = ", " == ", 1), &[]).and_then(done)
}
