//! Prime numbers, and what follows from the prime factors of a number.
use super::integers::sure;
use super::number::C;
use crate::prov::Basis::{Certified, Exact, Sampled};
use crate::registry::{attr::LISTABLE, f, Found, Function, Out};
use crate::data::seq::said;
use crate::{Cx, Grade, Kind, Stop};
use quod_expr::{sym, Expr, Sym};
use quod_num::{prime, Int};

pub(super) const FUNCTIONS: &[Function] = &[
    f("FactorInteger", "the prime factors and their exponents; FactorInteger[z, GaussianIntegers -> True] those among the numbers a + b I").attrs(LISTABLE).args(1, 2).search(factor, |a, v, claim| *claim == Expr::fn2(sym::EQUAL, Expr::call("FactorInteger", a.to_vec()), v.clone())).examples(&[("FactorInteger[12]", "{{2,2},{3,1}}"), ("FactorInteger[-6/7]", "{{-1,1},{2,1},{3,1},{7,-1}}")]),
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
    f("DivisorSigma", "DivisorSigma[k, n] is the sum of the k-th powers of the divisors, and k may be below 0").attrs(LISTABLE).args(2, 2).run(Exact, |cx, a| {
        // The divisors in the other order: the sum of 1/d^k is the sum of d^k over n^k
        if a[0].as_i64().is_some_and(|k| (-100_000..0).contains(&k)) && a[1].as_int().is_some() {
            return Ok(said("DivisorSigma[-a1,a2] Abs[a2]^a1", a));
        }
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
    f("Fibonacci", "the Fibonacci numbers 1, 1, 2, 3, 5, ...; Fibonacci[n, x] are the polynomials 1, x, x^2 + 1, ...").attrs(LISTABLE).args(1, 2).run(Exact, |cx, a| {
        if a.len() > 1 {
            let Some(n) = a[0].as_i64() else { return Ok(Out::Same) };
            if n.unsigned_abs() > 2000 {
                return cx.refuse(Kind::Budget, "These polynomials are worked out up to number 2000 here");
            }
            // Below 0: the same with the sign of (-1)^(n + 1)
            let sign = if n < 0 && n % 2 == 0 { -1 } else { 1 };
            let m = n.unsigned_abs() as i64;
            return Ok(said("a1 (Mod[a2,2]+Sum[Binomial[a2-$k-1,$k] a3^(a2-2$k-1),{$k,0,Floor[a2/2]-1}])", &[Expr::from(sign), Expr::from(m), a[1].clone()]));
        }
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
/// A fraction has the primes of its denominator with exponents below 0, and 1 is written {{1, 1}}.
fn factor(cx: &mut Cx, a: &[Expr]) -> Result<Found, Stop> {
    match gaussian(cx, a, "FactorInteger")? {
        Some(true) => return factor_gaussian(cx, &a[0]),
        Some(false) => {}
        None => return Ok(Found::Nothing),
    }
    let Some(r) = a[0].as_rat() else {
        return if C::of(&a[0]).is_some() { cx.refuse(Kind::Input, format!("FactorInteger needs an integer or a fraction, not {}", a[0].text(60).0)) } else { Ok(Found::Nothing) };
    };
    if r.is_zero() {
        return cx.refuse(Kind::Undefined, "0 has no prime factorization: every prime divides it");
    }
    let mut v: Vec<(Int, i64)> = vec![];
    if r.is_neg() { v.push((-Int::ONE, 1)) }
    v.extend(parted(cx, &r.num().abs())?.into_iter().map(|(p, k)| (p, k as i64)));
    v.extend(parted(cx, r.den())?.into_iter().map(|(p, k)| (p, -(k as i64))));
    v.sort();
    if v.is_empty() { v.push((Int::ONE, 1)) }
    let list = Expr::list(v.iter().map(|(p, k)| Expr::list(vec![Expr::int(p.clone()), Expr::from(*k)])).collect());
    if r.is_int() {
        let v: Vec<(Int, u32)> = v.iter().map(|(p, k)| (p.clone(), *k as u32)).collect();
        if let Some(p) = quod_check::factorization(r.num(), &v) {
            cx.because(Sym::new("FactorInteger"), Grade::Proved, "The factors multiply back to the number, and each was proved prime");
            return Ok(Found::Proved(list, p));
        }
    }
    let known = v.iter().all(|(p, _)| p.abs().is_one() || prime::certify(p) == Some(true));
    let (grade, why) = if known { (Grade::Certified, "a primality certificate was found for each") } else { (Grade::Checked, "each passes the Baillie-PSW primality test, which is not a proof") };
    cx.because(Sym::new("FactorInteger"), grade, format!("The factors multiply back exactly, and {why}"));
    Ok(Found::Weak(list, if known { Certified } else { Sampled }))
}
/// Is it asked for `GaussianIntegers -> True`? `None`: that is not known yet.
pub(super) fn gaussian(cx: &Cx, a: &[Expr], h: &str) -> Result<Option<bool>, Stop> {
    match a.get(1).map(|o| o.args_if(sym::RULE)) {
        None => Ok(Some(false)),
        Some(Some([k, v])) if k.is_sym("GaussianIntegers") && (v.is(sym::TRUE) || v.is(sym::FALSE)) => {
            if v.is(sym::FALSE) {
                return Ok(Some(false));
            }
            match C::of(&a[0]) {
                Some(z) if z.is_exact() && gauss_parts(&a[0]).is_some() => Ok(Some(true)),
                Some(_) => cx.refuse(Kind::Input, format!("{h} with GaussianIntegers needs a number a + b I with whole a and b, not {}", a[0].text(60).0)),
                None => Ok(None),
            }
        }
        _ => cx.refuse(Kind::Unsupported, format!("{h} knows the option GaussianIntegers -> True or False")),
    }
}
fn gauss_parts(e: &Expr) -> Option<(Int, Int)> {
    let z = C::of(e)?;
    let whole = |e: Expr| e.as_int().cloned();
    Some((whole(z.re.expr())?, whole(z.im.expr())?))
}
/// The primes `x + y I` with `x > 0` and `y >= 0`, and in front of them what is left of 1, -1, I and -I.
fn factor_gaussian(cx: &mut Cx, e: &Expr) -> Result<Found, Stop> {
    let Some((mut a, mut b)) = gauss_parts(e) else { return Ok(Found::Nothing) };
    if a.is_zero() && b.is_zero() {
        return cx.refuse(Kind::Undefined, "0 has no prime factorization: every prime divides it");
    }
    let norm = &a * &a + &b * &b;
    let mut out: Vec<(Int, Int, i64)> = vec![];
    // (a + b I)/(x + y I), if it is whole
    let over = |a: &Int, b: &Int, x: &Int, y: &Int| {
        let n = x * x + y * y;
        let (p, q) = (a * x + b * y, b * x - a * y);
        ((&p % &n).is_zero() && (&q % &n).is_zero()).then(|| (&p / &n, &q / &n))
    };
    let mut known = true;
    for (p, _) in parted(cx, &norm)? {
        known &= prime::certify(&p) == Some(true);
        let four = Int::from(4);
        let primes = if p == Int::from(2) {
            vec![(Int::ONE, Int::ONE)]
        } else if &p % &four == Int::from(3) {
            vec![(p.clone(), Int::ZERO)]
        } else {
            // A square root r of -1 modulo p, then the first remainders of p and r whose squares are below p
            let k = (&p - &Int::ONE) / four;
            let minus = &p - &Int::ONE;
            let mut c = Int::from(2);
            let r = loop {
                cx.spend(64)?;
                let r = c.modpow(&k, &p);
                if (&r * &r) % &p == minus {
                    break r;
                }
                c = c + Int::ONE;
            };
            let (mut x, mut y) = (p.clone(), r);
            while &y * &y > p {
                (x, y) = (y.clone(), &x % &y);
            }
            let z = &x % &y;
            let (s, t) = if y < z { (y, z) } else { (z, y) };
            vec![(s.clone(), t.clone()), (t, s)]
        };
        for (x, y) in primes {
            let mut n = 0;
            while let Some(q) = over(&a, &b, &x, &y) {
                cx.spend(16)?;
                (a, b) = q;
                n += 1;
            }
            if n > 0 {
                out.push((x, y, n));
            }
        }
    }
    let gauss = |x: Int, y: Int| Expr::call("Complex", vec![Expr::int(x), Expr::int(y)]);
    let mut v: Vec<Expr> = vec![];
    if !(a.is_one() && b.is_zero()) || out.is_empty() {
        v.push(Expr::list(vec![cx.value(&gauss(a, b))?, Expr::from(1)]));
    }
    for (x, y, n) in out {
        v.push(Expr::list(vec![cx.value(&gauss(x, y))?, Expr::from(n)]));
    }
    let (grade, why) = if known { (Grade::Certified, "a certificate was found that the squares of their lengths are made of primes") } else { (Grade::Checked, "the primes below them pass the Baillie-PSW test, which is not a proof") };
    cx.because(Sym::new("FactorInteger"), grade, format!("The factors divide the number exactly, and {why}"));
    Ok(Found::Weak(Expr::list(v), if known { Certified } else { Sampled }))
}
/// All prime factors of a number above 0, or a refusal that says how far it got.
fn parted(cx: &Cx, n: &Int) -> Result<Vec<(Int, u32)>, Stop> {
    let (v, left) = prime::factor_parts(n, 250_000_000);
    cx.spend(1)?;
    if left.is_empty() {
        return Ok(v);
    }
    let found = v.iter().map(|(p, k)| if *k == 1 { p.to_string() } else { format!("{p}^{k}") }).collect::<Vec<_>>().join(", ");
    let short = |n: &Int| { let t = n.to_string(); if t.len() > 24 { format!("{}…{} ({} digits)", &t[..10], &t[t.len() - 10..], t.len()) } else { t } };
    let rest = left.iter().map(|(m, _)| short(m)).collect::<Vec<_>>().join(" and ");
    cx.refuse(Kind::Budget, format!("{} could not be completely factored in the time allowed. {}The remaining part {rest} is composite, but no factor of it was found", short(n), if found.is_empty() { String::new() } else { format!("Prime factors found: {found}. ") }))
}
/// The prime factors without the sign. 0 has none.
fn factors(cx: &mut Cx, h: &str, x: &Expr) -> Result<Option<Vec<(Int, u32)>>, Stop> {
    let Some(n) = whole(cx, h, x)?.filter(|n| !n.is_zero()) else { return Ok(None) };
    let v = parted(cx, &n.abs())?;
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
