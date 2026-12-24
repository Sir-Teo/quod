//! Whole numbers: remainders, divisors, special numbers.
use crate::write::{rational, rows};
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::{prime, Int, Rat};

fn int(e: &Expr) -> Int {
    e.as_int().cloned().unwrap_or(Int::from(0))
}
fn truth(b: bool) -> R {
    Ok(Out::Done(Expr::bool(b)))
}
fn done(n: Int) -> R {
    Ok(Out::Done(Expr::int(n)))
}
/// All prime factors, or a sentence.
fn factors(cx: &mut Cx, n: &Int) -> R<Vec<(Int, u32)>> {
    const UNITS: u64 = 50_000_000;
    cx.spend(if n.bits() < 40 { 2000 } else { UNITS })?;
    match prime::factor_with(&n.abs(), UNITS) { (v, true) => Ok(v), _ => cx.refuse(No::Unsupported, say!("The prime factors of {n} were not found in the time there is", n = Expr::int(n.clone()))) }
}
/// How often it can be divided: IntegerExponent[1200, 10] is 2.
pub fn exponent(cx: &mut Cx, a: &[Expr]) -> R {
    let (mut n, b) = (int(&a[0]), int(&a[1]));
    if n.is_zero() || b.abs() < Int::from(2) {
        return cx.refuse(No::Undefined, if n.is_zero() { "0 can be divided without end" } else { "The divisor has to be 2 or more" });
    }
    cx.spend((n.bits() * n.bits()) as u64 / 32 + 10)?;
    let mut k = 0;
    loop {
        let (q, r) = n.divrem(&b);
        if !r.is_zero() {
            return Ok(Out::Done(Expr::from(k)));
        }
        n = q;
        k += 1;
    }
}
pub fn composite(cx: &mut Cx, a: &[Expr]) -> R {
    let n = int(&a[0]);
    cx.spend((n.bits() as u64).pow(3) / 16 + 100)?;
    if n < Int::from(2) {
        cx.note("Prime and composite are said of whole numbers from 2 on");
        return truth(false);
    }
    match prime::is_prime(&n) { Some(p) => truth(!p), None => cx.refuse(No::Unsupported, "Whether this number is prime was not settled") }
}
pub fn coprime(cx: &mut Cx, a: &[Expr]) -> R {
    let g = int(&a[0]).gcd(&int(&a[1]));
    if !g.is_one() {
        cx.note(say!("{g} divides both", g = Expr::int(g.clone())));
    }
    truth(g.is_one())
}
pub fn square_free(cx: &mut Cx, a: &[Expr]) -> R {
    let n = int(&a[0]);
    if n.is_zero() {
        return truth(false);
    }
    let v = factors(cx, &n)?;
    if let Some((p, _)) = v.iter().find(|p| p.1 > 1) {
        cx.note(say!("It can be divided by {p}^2", p = Expr::int(p.clone())));
    }
    truth(v.iter().all(|p| p.1 == 1))
}
/// The quotient is rounded down, so the remainder has the sign of the divisor.
fn divided(cx: &mut Cx, a: &[Expr]) -> R<(Int, Int)> {
    let (n, d) = (int(&a[0]), int(&a[1]));
    if d.is_zero() {
        return cx.refuse(No::Undefined, "Nothing can be divided by 0");
    }
    let (q, r) = n.div_floor(&d);
    if (n.is_neg() || d.is_neg()) && !r.is_zero() {
        let (q, r) = n.divrem(&d);
        cx.note(say!("The quotient is rounded down, as in mathematics. Many programming languages round towards 0 and give {q} and {r}", q = Expr::int(q), r = Expr::int(r)));
    }
    Ok((q, r))
}
pub fn quotient(cx: &mut Cx, a: &[Expr]) -> R {
    let (q, r) = divided(cx, a)?;
    Ok(Out::Done(Expr::list(vec![Expr::int(q), Expr::int(r)])))
}
fn check(cx: &mut Cx, a: &[Expr]) -> R<(Int, Int)> {
    let (q, r) = divided(cx, a)?;
    cx.note(say!("{n} = {d}×{q} + {r}", n = a[0], d = a[1], q = Expr::int(q.clone()), r = Expr::int(r.clone())));
    Ok((q, r))
}
pub fn division(cx: &mut Cx, a: &[Expr]) -> R {
    let (q, r) = check(cx, a)?;
    crate::write::text(format!("{q} remainder {r}"))
}
pub fn remainder(cx: &mut Cx, a: &[Expr]) -> R {
    done(check(cx, a)?.1)
}
pub fn inverse(cx: &mut Cx, a: &[Expr]) -> R {
    let m = int(&a[1]);
    let n = int(&a[0]).div_floor(&m).1;
    let (g, x, _) = n.xgcd(&m);
    if !g.is_one() {
        return cx.refuse(No::Undefined, say!("There is no inverse: {g} divides both numbers", g = Expr::int(g)));
    }
    done(x.div_floor(&m).1)
}
pub fn order(cx: &mut Cx, a: &[Expr]) -> R {
    let m = int(&a[1]);
    let n = int(&a[0]).div_floor(&m).1;
    let g = n.gcd(&m);
    if !g.is_one() {
        return cx.refuse(No::Undefined, say!("No power gives 1: {g} divides both numbers", g = Expr::int(g)));
    }
    let phi = totient(&factors(cx, &m)?);
    let mut k = phi.clone();
    for (p, e) in factors(cx, &phi)? {
        for _ in 0..e {
            let less = k.divrem(&p).0;
            cx.spend((m.bits() as u64).pow(3) / 16 + 100)?;
            if !n.modpow(&less, &m).is_one() {
                break;
            }
            k = less;
        }
    }
    done(k)
}
fn totient(v: &[(Int, u32)]) -> Int {
    v.iter().fold(Int::from(1), |s, (p, e)| &(&s * &p.pow(*e as u64 - 1)) * &(p - &Int::from(1)))
}
/// The smallest one. There is one for 2, 4, a power of an odd prime, and twice that.
pub fn root(cx: &mut Cx, a: &[Expr]) -> R {
    let m = int(&a[0]);
    let v = factors(cx, &m)?;
    let odd = v.iter().filter(|p| !p.0.is_even()).count();
    let twos = v.iter().find(|p| p.0.is_even()).map_or(0, |p| p.1);
    if !(odd == 0 && twos <= 2 || odd == 1 && twos <= 1) {
        return cx.refuse(No::Undefined, "There is none. Primitive roots exist for 2, 4, the powers of an odd prime, and twice these");
    }
    let phi = totient(&v);
    let tests: Vec<Int> = factors(cx, &phi)?.iter().map(|p| phi.divrem(&p.0).0).collect();
    let mut g = Int::from(1);
    loop {
        cx.spend((tests.len() as u64 + 1) * ((m.bits() as u64).pow(3) / 16 + 100))?;
        if g.gcd(&m).is_one() && tests.iter().all(|k| !g.modpow(k, &m).is_one()) {
            return done(g);
        }
        g = &g + &Int::from(1);
    }
}
pub fn jacobi(cx: &mut Cx, a: &[Expr]) -> R {
    let mut n = int(&a[1]);
    if n.is_even() || n.is_neg() {
        return cx.refuse(No::Undefined, "The lower number has to be odd and above 0");
    }
    cx.spend((n.bits() * n.bits()) as u64 + 100)?;
    let (mut a, mut s) = (int(&a[0]).div_floor(&n).1, 1);
    let low = |n: &Int, m: i64| (n % &Int::from(m)).to_i64().unwrap_or(0);
    while !a.is_zero() {
        while a.is_even() {
            a = a.shr(1);
            if matches!(low(&n, 8), 3 | 5) {
                s = -s;
            }
        }
        if low(&a, 4) == 3 && low(&n, 4) == 3 {
            s = -s;
        }
        (a, n) = (&n % &a, a);
    }
    Ok(Out::Done(Expr::from(if n.is_one() { s } else { 0 })))
}
pub fn divisor_sum(cx: &mut Cx, a: &[Expr]) -> R {
    let n = int(&a[0]);
    if n.is_neg() || n.is_zero() {
        return cx.refuse(No::Undefined, "Divisors are added up for whole numbers from 1 on");
    }
    let mut v = vec![Int::from(1)];
    for (p, e) in factors(cx, &n)? {
        if v.len() * (e as usize + 1) > 20_000 {
            return cx.refuse(No::Unsupported, "This number has more than 20000 divisors");
        }
        v = (0..=e as u64).flat_map(|k| v.iter().map(|d| d * &p.pow(k)).collect::<Vec<_>>()).collect();
    }
    v.sort();
    cx.spend(100 * v.len() as u64)?;
    Ok(Out::Eval(Expr::call("Plus", v.into_iter().map(|d| Expr::apply(a[1].clone(), vec![Expr::int(d)])).collect())))
}
/// The exponents p for which 2^p - 1 is prime, which give all even perfect numbers.
const MERSENNE: [u64; 20] = [2, 3, 5, 7, 13, 17, 19, 31, 61, 89, 107, 127, 521, 607, 1279, 2203, 2281, 3217, 4253, 4423];
fn perfect_of(p: u64) -> Int {
    &Int::ONE.shl(p as usize - 1) * &(&Int::ONE.shl(p as usize) - &Int::ONE)
}
pub fn perfect(cx: &mut Cx, a: &[Expr]) -> R {
    match a[0].as_i64().and_then(|n| MERSENNE.get(usize::try_from(n - 1).ok()?)) {
        Some(p) => {
            cx.note(say!("It is 2^{a} (2^{p} - 1)", a = *p as i64 - 1, p = *p as i64));
            done(perfect_of(*p))
        }
        None => cx.refuse(No::Unsupported, "Perfect numbers are known here from the 1st to the 20th"),
    }
}
pub fn is_perfect(cx: &mut Cx, a: &[Expr]) -> R {
    let n = int(&a[0]);
    if n < Int::from(2) {
        return truth(false);
    }
    if !n.is_even() {
        if n.bits() > 4980 {
            return cx.refuse(No::Unsupported, "Nobody knows whether there is an odd perfect number of this size");
        }
        cx.note("No odd number up to 10^1500 is perfect, as Ochem and Rao showed in 2012");
        return truth(false);
    }
    // Euler: an even one is 2^(p - 1) (2^p - 1) with the second factor prime
    let p = (0..n.bits()).find(|k| n.bit(*k)).unwrap_or(0) as u64 + 1;
    let ok = p < 20_000 && perfect_of(p) == n;
    cx.spend(p.pow(3) / 8 + 100)?;
    if ok {
        return match prime::is_prime(&(&Int::ONE.shl(p as usize) - &Int::ONE)) { Some(b) => truth(b), None => cx.refuse(No::Unsupported, "Whether this number is perfect was not settled") };
    }
    if n.bits() < 40 {
        let v = factors(cx, &n)?;
        let sum = v.iter().fold(Int::from(1), |s, (p, e)| &s * &(&(&p.pow(*e as u64 + 1) - &Int::ONE) / &(p - &Int::ONE)));
        cx.note(say!("Its other divisors add up to {s}", s = Expr::int(&sum - &n)));
    }
    truth(false)
}
pub fn polygonal(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, n) = (int(&a[0]), int(&a[1]));
    if s < Int::from(3) || n.is_neg() {
        return cx.refuse(No::Undefined, "This needs 3 sides or more, and a place from 0 on");
    }
    done(&(&(&(&s - &Int::from(2)) * &(&n * &n)) - &(&(&s - &Int::from(4)) * &n)) / &Int::from(2))
}
pub fn pythagorean(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(most) = a[0].as_i64().filter(|n| (1..=2000).contains(n)) else { return cx.refuse(No::Unsupported, "The longest side can go up to 2000 here") };
    cx.spend((most * most) as u64 / 2 + 100)?;
    let mut v = vec![];
    for c in 1..=most {
        let (mut x, mut y) = (1, c - 1);
        while x < y {
            match (x * x + y * y).cmp(&(c * c)) {
                std::cmp::Ordering::Less => x += 1,
                std::cmp::Ordering::Greater => y -= 1,
                _ => { v.push(Expr::ints(vec![x, y, c])); x += 1; y -= 1 }
            }
        }
    }
    Ok(Out::Done(Expr::list(v)))
}
pub fn is_sizes(e: &Expr) -> bool {
    e.is_list() && (1..=30).contains(&e.len()) && (0..e.len()).all(|k| e.at(k).and_then(|x| quod_area::draw::num(&x)).is_some_and(|x| x > 0.0))
}
/// `{25, 10, 5, 1}`
pub fn sizes(t: &str) -> Option<Expr> {
    let v = t.trim().strip_prefix('{')?.strip_suffix('}')?.split(',').map(|x| quod_area::unit::exact(x.trim())).collect::<Option<Vec<_>>>()?;
    Some(Expr::list(v)).filter(is_sizes)
}
/// In as few pieces as possible. Taking the largest first is not always best: 30 from {25, 10, 1} is 10 + 10 + 10.
pub fn decompose(cx: &mut Cx, a: &[Expr]) -> R {
    let x = rational(cx, &a[0])?;
    let units = (0..a[1].len()).filter_map(|k| a[1].at(k)).map(|e| rational(cx, &e)).collect::<R<Vec<_>>>()?;
    if x.is_neg() {
        return cx.refuse(No::Input, "An amount from 0 on is needed");
    }
    let all = units.iter().chain([&x]).fold(Int::from(1), |l, r| l.lcm(r.den()));
    let scaled = |r: &Rat| (r * &Rat::from(all.clone())).to_i64();
    let common = units.iter().filter_map(scaled).fold(Int::from(0), |g, n| g.gcd(&Int::from(n))).to_i64().unwrap_or(1).max(1);
    let (Some(n), Some(v)) = (scaled(&x), units.iter().map(|u| scaled(u).map(|n| n / common)).collect::<Option<Vec<_>>>()) else { return cx.refuse(No::Unsupported, "These numbers are too large to be taken apart here") };
    let none = "This amount cannot be made of these pieces exactly";
    if n % common != 0 {
        return cx.refuse(No::Undefined, none);
    }
    let n = usize::try_from(n / common).unwrap_or(usize::MAX);
    if n > 1_000_000 {
        return cx.refuse(No::Unsupported, "This amount is too large for these small pieces to be settled here");
    }
    cx.spend((n * v.len()) as u64 * 4 + 100)?;
    let _room = cx.room(n as u64 * 8)?;
    // How many pieces an amount needs, and the last of them
    let mut best: Vec<(u32, u32)> = vec![(u32::MAX, 0); n + 1];
    best[0] = (0, 0);
    for m in 1..=n {
        for (k, u) in v.iter().enumerate().filter(|u| *u.1 as usize <= m) {
            let c = best[m - *u as usize].0.saturating_add(1);
            if c < best[m].0 {
                best[m] = (c, k as u32);
            }
        }
    }
    if best[n].0 == u32::MAX {
        return cx.refuse(No::Undefined, none);
    }
    let (mut m, mut out) = (n, vec![0i64; v.len()]);
    while m > 0 {
        out[best[m].1 as usize] += 1;
        m -= v[best[m].1 as usize] as usize;
    }
    cx.note(say!("Together {n} pieces, and no way needs fewer", n = best[n].0 as i64));
    Ok(Out::Done(Expr::ints(out)))
}
pub fn coins(cx: &mut Cx, a: &[Expr]) -> R {
    let Out::Done(v) = decompose(cx, a)? else { return Ok(Out::Same) };
    let name = |e: &Expr| e.as_rat().and_then(|r| crate::round::plain(&r)).unwrap_or(e.to_string());
    rows((0..v.len()).filter_map(|k| Some((name(&a[1].at(k)?), v.at(k)?))).filter(|r| !r.1.is_int(0)).collect())
}
/// The largest number of this kind has 39 digits, so a longer one is settled without a power.
pub fn armstrong(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].to_string();
    if t.len() > 60 || t.starts_with('-') {
        return truth(false);
    }
    let power = |c: char| Int::from(c.to_digit(10).unwrap_or(0) as i64).pow(t.len() as u64);
    let sum = t.chars().map(power).fold(Int::from(0), |a, b| &a + &b);
    cx.note(say!("{sum} = {s}", sum = t.chars().map(|c| format!("{c}^{}", t.len())).collect::<Vec<_>>().join(" + "), s = Expr::int(sum.clone())));
    truth(sum.to_string() == t)
}
/// 0 and 1 are neither, and so is everything below 0.
pub fn prime_or_composite(cx: &mut Cx, a: &[Expr]) -> R {
    let n = int(&a[0]);
    if n < Int::from(2) {
        cx.note("Prime and composite are said of whole numbers from 2 on");
        return Ok(Out::Done(Expr::str("neither")));
    }
    cx.spend((n.bits() as u64).pow(3) / 16 + 100)?;
    match prime::is_prime(&n) { Some(p) => Ok(Out::Done(Expr::str(if p { "prime" } else { "composite" }))), None => cx.refuse(No::Unsupported, "Whether this number is prime was not settled") }
}
