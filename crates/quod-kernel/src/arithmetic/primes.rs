//! Prime numbers, and what follows from the prime factors of a number.
use super::integers::sure;
use super::number::C;
use crate::prov::Basis::Exact;
use crate::registry::{attr::LISTABLE, f, Function, Out};
use crate::{Cx, Kind, Stop};
use quod_expr::Expr;
use quod_num::{prime, Int};

pub(super) const FUNCTIONS: &[Function] = &[
    f("Prime", "Prime[n] is the n-th prime number").attrs(LISTABLE).args(1, 1).run(Exact, |cx, a| {
        let Some(n) = whole(cx, "Prime", &a[0])? else { return Ok(Out::Same) };
        let Some(k) = n.to_i64().filter(|k| *k > 0) else { return if n.signum() > 0 { far(cx) } else { cx.refuse(Kind::Undefined, "The prime numbers are counted from 1") } };
        if k > 2_000_000 { return far(cx) }
        // The k-th prime is below k (ln k + ln ln k) from the sixth on
        let l = (k as f64).ln();
        let all = sieve(cx, (k as f64 * (l + l.max(1.0).ln()) + 20.0) as usize)?;
        Ok(Out::Done(Expr::from(all[k as usize - 1] as i64)))
    }).examples(&[("Prime[10]", "29"), ("Prime[{1,2,3}]", "{2,3,5}")]),
    f("PrimePi", "how many prime numbers there are up to x").attrs(LISTABLE).args(1, 1).run(Exact, |cx, a| {
        let floor = Expr::call("Floor", vec![a[0].clone()]);
        let Some(n) = cx.value(&floor)?.as_int().cloned() else { return Ok(Out::Same) };
        if n.signum() <= 0 { return Ok(Out::Done(0.into())) }
        let Some(n) = n.to_i64().filter(|n| *n <= 50_000_000) else { return far(cx) };
        Ok(Out::Done(Expr::from(sieve(cx, n as usize)?.len() as i64)))
    }).examples(&[("PrimePi[100]", "25")]),
    f("NextPrime", "NextPrime[n] is the next prime number after n, NextPrime[n, k] the k-th after it, or before it for a k below 0").attrs(LISTABLE).args(1, 2).run(Exact, |cx, a| {
        let (Some(x), Some(k)) = (a[0].as_rat(), a.get(1).map_or(Some(1), Expr::as_i64)) else { return Ok(Out::Same) };
        if k.unsigned_abs() > 100_000 { return cx.refuse(Kind::Budget, "This many steps from one prime number to the next are too many") }
        // Above x, or below it
        let mut n = if k < 0 { -(-&x).floor() } else { x.floor() };
        let step = if k < 0 { -Int::ONE } else { Int::ONE };
        for _ in 0..k.unsigned_abs() {
            loop {
                n = &n + &step;
                cx.spend(1)?;
                match prime::is_prime(&n.abs()) {
                    Some(true) => break,
                    Some(false) => {}
                    None => return cx.refuse(Kind::Budget, "The next prime number could not be found in the time allowed"),
                }
            }
        }
        if k != 0 { sure(cx, &n.abs()) }
        Ok(Out::Done(Expr::int(n)))
    }).examples(&[("NextPrime[13]", "17"), ("NextPrime[13,-1]", "11")]),
    f("Divisors", "the numbers that divide n").attrs(LISTABLE).args(1, 1).run(Exact, |cx, a| {
        let Some(fs) = factors(cx, "Divisors", &a[0])? else { return Ok(Out::Same) };
        let count: f64 = fs.iter().map(|f| f.1 as f64 + 1.0).product();
        if count > 1e6 { return cx.refuse(Kind::Budget, format!("This number has about {count:.0} divisors, too many to list")) }
        let mut v = vec![Int::ONE];
        for (p, k) in &fs {
            v = v.iter().flat_map(|d| (0..=*k).map(|j| d * &p.pow(j as u64)).collect::<Vec<_>>()).collect();
        }
        v.sort();
        Ok(Out::Done(Expr::list(v.into_iter().map(Expr::int).collect())))
    }).examples(&[("Divisors[12]", "{1,2,3,4,6,12}")]),
    f("DivisorSigma", "DivisorSigma[k, n] is the sum of the k-th powers of the divisors").attrs(LISTABLE).args(2, 2).run(Exact, |cx, a| {
        let Some(k) = a[0].as_i64().filter(|k| (0..=100_000).contains(k)) else { return Ok(Out::Same) };
        let Some(fs) = factors(cx, "DivisorSigma", &a[1])? else { return Ok(Out::Same) };
        let one = |(p, e): &(Int, u32)| (0..=*e as u64).fold(Int::ZERO, |s, j| s + p.pow(j * k as u64));
        Ok(Out::Done(Expr::int(fs.iter().fold(Int::ONE, |v, f| v * one(f)))))
    }).examples(&[("DivisorSigma[1,6]", "12")]),
    f("EulerPhi", "how many numbers up to n share no factor with n").attrs(LISTABLE).args(1, 1).run(Exact, |cx, a| {
        if a[0].is_int(0) { return Ok(Out::Done(0.into())) }
        Ok(factors(cx, "EulerPhi", &a[0])?.map_or(Out::Same, |fs| Out::Done(Expr::int(fs.iter().fold(Int::ONE, |v, (p, k)| v * p.pow(*k as u64 - 1) * (p - &Int::ONE))))))
    }).examples(&[("EulerPhi[12]", "4")]),
    f("MoebiusMu", "0 if a square divides n, and otherwise 1 or -1 for an even or odd number of prime factors").attrs(LISTABLE).args(1, 1).run(Exact, |cx, a| {
        if a[0].is_int(0) { return Ok(Out::Done(0.into())) }
        Ok(factors(cx, "MoebiusMu", &a[0])?.map_or(Out::Same, |fs| Out::Done(if fs.iter().any(|f| f.1 > 1) { 0 } else if fs.len() % 2 == 0 { 1 } else { -1 }.into())))
    }).examples(&[("MoebiusMu[30]", "-1")]),
    f("PowerMod", "PowerMod[a, b, m] is the remainder of a^b on division by m").attrs(LISTABLE).args(3, 3).run(Exact, |cx, a| {
        let [Some(b), Some(e), Some(m)] = [&a[0], &a[1], &a[2]].map(|x| x.as_int().cloned()) else { return Ok(Out::Same) };
        if m.signum() <= 0 { return Ok(Out::Same) }
        if !e.is_neg() { return Ok(Out::Done(Expr::int(b.modpow(&e, &m)))) }
        let (g, x, _) = b.xgcd(&m);
        if !g.is_one() { return cx.refuse(Kind::Undefined, format!("{b} has no inverse modulo {m}, because both are divisible by {g}")) }
        Ok(Out::Done(Expr::int(x.modpow(&-e, &m))))
    }).examples(&[("PowerMod[2,10,7]", "2"), ("PowerMod[3,-1,7]", "5")]),
    f("Divisible", "Divisible[n, m]: is n a multiple of m?").attrs(LISTABLE).args(2, 2).run(Exact, |_, a| {
        let (Some(n), Some(m)) = (a[0].as_rat(), a[1].as_rat().filter(|m| !m.is_zero())) else { return Ok(Out::Same) };
        Ok(Out::Done(Expr::bool((&n / &m).is_int())))
    }).examples(&[("Divisible[12,4]", "True")]),
    f("Fibonacci", "the Fibonacci numbers 1, 1, 2, 3, 5, ...").attrs(LISTABLE).args(1, 1).run(Exact, |cx, a| {
        let Some(n) = a[0].as_i64().filter(|n| n.unsigned_abs() <= 1_000_000) else { return Ok(Out::Same) };
        cx.spend(1 + n.unsigned_abs() / 100)?;
        let v = fibonacci(n.unsigned_abs()).0;
        Ok(Out::Done(Expr::int(if n < 0 && n % 2 == 0 { -v } else { v })))
    }).examples(&[("Fibonacci[10]", "55"), ("Fibonacci[-2]", "-1")]),
];
fn far<T>(cx: &Cx) -> Result<T, Stop> {
    cx.refuse(Kind::Budget, "The prime numbers are only counted up to 50 million here, which are the first two million of them")
}
/// The whole number, nothing where a name may still become one, and a refusal for other numbers.
fn whole(cx: &Cx, h: &str, x: &Expr) -> Result<Option<Int>, Stop> {
    match x.as_int() {
        None if C::of(x).is_some() => cx.refuse(Kind::Input, format!("{h} needs an integer, not {}", x.text(60).0)),
        n => Ok(n.cloned()),
    }
}
/// The prime factors without the sign. 0 has none.
fn factors(cx: &mut Cx, h: &str, x: &Expr) -> Result<Option<Vec<(Int, u32)>>, Stop> {
    let Some(n) = whole(cx, h, x)?.filter(|n| !n.is_zero()) else { return Ok(None) };
    let (v, done) = prime::factor_with(&n.abs(), 250_000_000);
    cx.spend(1)?;
    if !done {
        return cx.refuse(Kind::Budget, format!("{h} needs the prime factors of its argument, and they could not all be found in the time allowed"));
    }
    v.iter().for_each(|(p, _)| sure(cx, p));
    Ok(Some(v))
}
/// All prime numbers up to n.
fn sieve(cx: &Cx, n: usize) -> Result<Vec<u32>, Stop> {
    cx.spend(1 + n as u64 / 8)?;
    let _room = cx.reserve(n as u64 + 1)?;
    let (mut left, mut v) = (vec![true; n + 1], vec![]);
    for p in 2..=n {
        if left[p] {
            v.push(p as u32);
            if p <= n / p { (p * p..=n).step_by(p).for_each(|j| left[j] = false) }
        }
    }
    Ok(v)
}
/// Two that follow each other, doubling the index each time.
fn fibonacci(n: u64) -> (Int, Int) {
    if n == 0 { return (Int::ZERO, Int::ONE) }
    let (a, b) = fibonacci(n / 2);
    let (c, d) = (&a * &(&(&b + &b) - &a), &a * &a + &b * &b);
    if n % 2 == 0 { (c, d) } else { (d.clone(), c + d) }
}
