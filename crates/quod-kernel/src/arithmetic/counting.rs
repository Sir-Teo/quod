//! Whole numbers that count something, the sequences of Bernoulli, Euler, Stirling and Bell, and systems of remainders.
use super::R;
use crate::prov::Basis::*;
use crate::registry::{attr::*, f, Function, Out};
use crate::{Cx, Kind, Stop};
use quod_expr::{sym, Expr};
use quod_num::{Int, Rat};

pub(super) const FUNCTIONS: &[Function] = &[
    f("ExtendedGCD", "ExtendedGCD[a, b] is {g, {s, t}} with g = s a + t b, the greatest common divisor").args(1, usize::MAX).run(Exact, |cx, a| {
        let Some(v) = whole(a) else { return if a.iter().any(|x| x.is_number()) && a.iter().all(|x| x.is_number()) { cx.refuse(Kind::Input, "ExtendedGCD needs whole numbers") } else { Ok(Out::Same) } };
        let (mut g, mut s) = (Int::ZERO, vec![]);
        for x in &v {
            let (h, p, q) = cx.afford(g.try_xgcd(x))?;
            s.iter_mut().for_each(|c: &mut Int| *c = &*c * &p);
            s.push(q);
            g = h;
        }
        if g.is_neg() {
            g = -g;
            s.iter_mut().for_each(|c| *c = -&*c);
        }
        Ok(Out::Done(Expr::list(vec![Expr::int(g), Expr::list(s.into_iter().map(Expr::int).collect())])))
    }).examples(&[("ExtendedGCD[12,18]", "{6,{-1,1}}")]),
    f("ChineseRemainder", "ChineseRemainder[{r1, r2}, {m1, m2}] is the least number x >= 0 with these remainders on division by m1 and m2; with a third argument d, the least x >= d").args(2, 3).run(Exact, |cx, a| {
        let one = |e: &Expr| whole(&if e.is_list() { (0..e.len()).map(|k| e.at(k).unwrap()).collect() } else { vec![e.clone()] });
        let (Some(r), Some(m)) = (one(&a[0]), one(&a[1])) else { return Ok(Out::Same) };
        let from = match a.get(2).map(|d| d.as_int()) {
            None => Int::ZERO,
            Some(Some(d)) => d.clone(),
            Some(None) => return Ok(Out::Same),
        };
        if r.len() != m.len() {
            return cx.refuse(Kind::Input, "There has to be one remainder for each number that is divided by");
        }
        if m.iter().any(|m| m.is_zero()) {
            return cx.refuse(Kind::Undefined, "There is no remainder on division by 0");
        }
        let (mut x, mut n) = (Int::ZERO, Int::ONE);
        for (r, m) in r.iter().zip(&m) {
            let m = m.abs();
            let (g, s, _) = cx.afford(n.try_xgcd(&m))?;
            let (q, rest) = (r - &x).divrem(&g);
            if !rest.is_zero() {
                return cx.refuse(Kind::Undefined, "No whole number has all of these remainders");
            }
            let part = &m / &g;
            x = &x + &(&n * &(&q * &s).div_floor(&part).1);
            n = &n * &part;
        }
        Ok(Out::Done(Expr::int(&from + &(&x - &from).div_floor(&n).1)))
    }).examples(&[("ChineseRemainder[{2,3,2},{3,5,7}]", "23")]),
    f("IntegerPartitions", "IntegerPartitions[n] lists the ways to write n as a sum; IntegerPartitions[n, k] those with at most k parts, {k} with exactly k; a third argument lists the parts allowed").args(1, 4).run(Exact, partitions)
        .examples(&[("IntegerPartitions[4]", "{{4},{3,1},{2,2},{2,1,1},{1,1,1,1}}"), ("IntegerPartitions[5,{2}]", "{{4,1},{3,2}}"), ("Length[IntegerPartitions[100,All,{50,20,10,5}]]", "49")]),
    f("PartitionsP", "in how many ways n can be written as a sum").attrs(LISTABLE | NUMERIC).args(1, 1).run(Exact, |cx, a| {
        let Some(n) = index(cx, &a[0], "PartitionsP")? else { return Ok(Out::Same) };
        // Euler: p(n) is the sum of p(n - k (3 k - 1)/2) with signs + + - - ...
        let _room = cx.reserve(64 * n as u64)?;
        let mut p = vec![Int::ONE];
        for m in 1..=n {
            let mut s = Int::ZERO;
            for k in 1.. {
                let g = k * (3 * k - 1) / 2;
                if g > m {
                    break;
                }
                let mut t = p[m - g].clone();
                if g + k <= m {
                    t = &t + &p[m - g - k];
                }
                s = if k % 2 == 1 { &s + &t } else { &s - &t };
            }
            cx.spend(8 * (m as f64).sqrt() as u64 * (1 + s.bits() as u64 / 64))?;
            p.push(s);
        }
        Ok(Out::Done(Expr::int(p.pop().unwrap())))
    }).examples(&[("PartitionsP[100]", "190569292")]),
    f("PartitionsQ", "in how many ways n can be written as a sum of different numbers").attrs(LISTABLE | NUMERIC).args(1, 1).run(Exact, |cx, a| {
        let Some(n) = index(cx, &a[0], "PartitionsQ")? else { return Ok(Out::Same) };
        let _room = cx.reserve(64 * n as u64)?;
        let mut q = vec![Int::ZERO; n + 1];
        q[0] = Int::ONE;
        for k in 1..=n {
            cx.spend((n - k + 1) as u64 * 4)?;
            for m in (k..=n).rev() {
                q[m] = &q[m] + &q[m - k];
            }
        }
        Ok(Out::Done(Expr::int(q.pop().unwrap())))
    }).examples(&[("PartitionsQ[10]", "10")]),
    f("CatalanNumber", "the n-th Catalan number: Binomial[2n, n]/(n + 1)").attrs(LISTABLE | NUMERIC).args(1, 1).run(Exact, |cx, a| Ok(match a[0].as_int() {
        Some(n) if n.is_neg() => Out::Done(match n.to_i64() {
            Some(-1) => Expr::from(-1),
            _ => Expr::from(0),
        }),
        Some(n) => Out::Eval(Expr::fn2(sym::TIMES, Expr::rat(Rat::new(1.into(), n + &Int::ONE)), Expr::call("Binomial", vec![Expr::int(n * &Int::from(2)), a[0].clone()]))),
        None => not_whole(cx, &a[0])?,
    })).examples(&[("Table[CatalanNumber[n],{n,0,5}]", "{1,1,2,5,14,42}")]),
    f("LucasL", "the Lucas numbers 1, 3, 4, 7, 11, ...").attrs(LISTABLE | NUMERIC).args(1, 1).run(Exact, |cx, a| {
        let Some(n) = a[0].as_i64() else { return not_whole(cx, &a[0]) };
        // L(2k) = L(k)^2 - 2 (-1)^k and L(2k+1) = L(k) L(k+1) - (-1)^k.
        let (mut x, mut y, mut odd) = (Int::from(2), Int::ONE, false);
        for b in (0..64 - n.unsigned_abs().leading_zeros()).rev() {
            let (e, one) = (Int::from(if odd { -1 } else { 1 }), n.unsigned_abs() >> b & 1 == 1);
            let mid = &cx.afford(x.try_mul(&y))? - &e;
            (x, y) = if one { (mid, &cx.afford(y.try_mul(&y))? + &(&e * &Int::from(2))) } else { (&cx.afford(x.try_mul(&x))? - &(&e * &Int::from(2)), mid) };
            odd = one;
        }
        Ok(Out::Done(Expr::int(if n < 0 && odd { -x } else { x })))
    }).examples(&[("Table[LucasL[n],{n,5}]", "{1,3,4,7,11}")]),
    f("Subfactorial", "how many ways there are to put n things in order so that none stays in its place").attrs(LISTABLE | NUMERIC).args(1, 1).run(Exact, |cx, a| {
        let Some(n) = index(cx, &a[0], "Subfactorial")? else { return Ok(Out::Same) };
        let mut d = Int::ONE;
        for k in 1..=n as i64 {
            cx.spend(2 + d.bits() as u64 / 64)?;
            d = &(&d * &Int::from(k)) + &Int::from(if k % 2 == 0 { 1 } else { -1 });
        }
        Ok(Out::Done(Expr::int(d)))
    }).examples(&[("Subfactorial[5]", "44")]),
    f("BernoulliB", "BernoulliB[n] is the n-th Bernoulli number, with -1/2 for n = 1; BernoulliB[n, x] the polynomial").attrs(LISTABLE | NUMERIC).args(1, 2).run(Exact, |cx, a| {
        let Some(n) = index(cx, &a[0], "BernoulliB")? else { return Ok(Out::Same) };
        let Some(x) = a.get(1) else {
            return Ok(Out::Done(Expr::rat(if n > 1 && n % 2 == 1 { Rat::zero() } else { bernoulli(cx, n)?.pop().unwrap() })));
        };
        let b = bernoulli(cx, n)?;
        let c = (0..=n).map(|k| Ok(&b[n - k] * &Rat::from(choose(cx, n, k)?))).collect::<Result<Vec<_>, Stop>>()?;
        super::classical::at(cx, &c, x)
    }).examples(&[("BernoulliB[10]", "5/66"), ("BernoulliB[2,x]", "1/6-x+x^2")]),
    f("EulerE", "EulerE[n] is the n-th Euler number; EulerE[n, x] the polynomial").attrs(LISTABLE | NUMERIC).args(1, 2).run(Exact, |cx, a| {
        let Some(n) = index(cx, &a[0], "EulerE")? else { return Ok(Out::Same) };
        let Some(x) = a.get(1) else {
            return Ok(Out::Done(Expr::int(if n % 2 == 1 { Int::ZERO } else { euler(cx, n / 2)? })));
        };
        // E_k(0) = -2 (2^(k+1) - 1) B_(k+1)/(k+1)
        let b = bernoulli(cx, n + 1)?;
        let zero = |k: usize| &(&b[k + 1] * &Rat::from(&Int::ONE - &Int::ONE.shl(k + 1))) * &Rat::frac(2, k as i64 + 1);
        let c = (0..=n).map(|k| Ok(&(if n == k { Rat::one() } else { zero(n - k) }) * &Rat::from(choose(cx, n, k)?))).collect::<Result<Vec<_>, Stop>>()?;
        super::classical::at(cx, &c, x)
    }).examples(&[("Table[EulerE[n],{n,0,6}]", "{1,0,-1,0,5,0,-61}"), ("EulerE[2,x]", "-x+x^2")]),
    f("HarmonicNumber", "HarmonicNumber[n] is 1 + 1/2 + ... + 1/n; HarmonicNumber[n, r] sums 1/k^r").attrs(LISTABLE | NUMERIC).args(1, 2).run(Exact, |cx, a| {
        let (Some(n), Some(r)) = (a[0].as_i64().filter(|n| *n >= 0), a.get(1).map_or(Some(1), |r| r.as_i64())) else { return Ok(Out::Same) };
        // Two halves at a time, so that the long numbers are few.
        let term = |k: i64| if r >= 0 { Int::from(k).try_pow(r as u64).map(|d| Rat::new(1.into(), d)) } else { Int::from(k).try_pow(r.unsigned_abs()).map(Rat::from) };
        let _room = cx.reserve(64 * n as u64)?;
        let mut v = vec![];
        for k in 1..=n {
            cx.spend(4)?;
            v.push(cx.afford(term(k))?);
        }
        while v.len() > 1 {
            v = v.chunks(2).map(|p| p.get(1).map_or(Ok(p[0].clone()), |q| cx.afford(p[0].try_add(q)))).collect::<Result<_, _>>()?;
        }
        Ok(Out::Done(Expr::rat(v.pop().unwrap_or(Rat::zero()))))
    }).examples(&[("HarmonicNumber[4]", "25/12"), ("HarmonicNumber[3,2]", "49/36")]),
    f("StirlingS1", "StirlingS1[n, m] counts, with the sign (-1)^(n-m), the ways to order n things in m cycles").attrs(LISTABLE | NUMERIC).args(2, 2).run(Exact, |cx, a| stirling(cx, a, "StirlingS1", |n, _, up, left| left - &(&Int::from(n as i64 - 1) * up)))
        .examples(&[("StirlingS1[5,2]", "-50")]),
    f("StirlingS2", "StirlingS2[n, m] counts the ways to divide n things into m groups").attrs(LISTABLE | NUMERIC).args(2, 2).run(Exact, |cx, a| stirling(cx, a, "StirlingS2", |_, m, up, left| left + &(&Int::from(m as i64) * up)))
        .examples(&[("StirlingS2[5,2]", "15")]),
    f("BellB", "BellB[n] counts the ways to divide n things into groups; BellB[n, x] sums StirlingS2[n, k] x^k").attrs(LISTABLE | NUMERIC).args(1, 2).run(Exact, |cx, a| {
        let Some(n) = index(cx, &a[0], "BellB")? else { return Ok(Out::Same) };
        let row = stirling_row(cx, n, n, &|_, m, up, left| left + &(&Int::from(m as i64) * up))?;
        match a.get(1) {
            Some(x) => super::classical::at(cx, &row.into_iter().map(Rat::from).collect::<Vec<_>>(), x),
            None => Ok(Out::Done(Expr::int(row.iter().fold(Int::ZERO, |s, x| &s + x)))),
        }
    }).examples(&[("BellB[5]", "52"), ("BellB[3,x]", "x+3x^2+x^3")]),
];

fn whole(a: &[Expr]) -> Option<Vec<Int>> {
    a.iter().map(|x| x.as_int().cloned()).collect()
}
/// `Same` for something that may become a whole number.
fn not_whole(cx: &Cx, e: &Expr) -> R {
    if e.is_number() { cx.refuse(Kind::Unsupported, format!("This is worked out only for whole numbers here, and {} is none", e.text(60).0)) } else { Ok(Out::Same) }
}
/// A number of a place in a sequence that begins with 0.
pub(super) fn index(cx: &Cx, e: &Expr, name: &str) -> Result<Option<usize>, Stop> {
    match e.as_int() {
        Some(n) if n.is_neg() => cx.refuse(Kind::Undefined, format!("{name} begins with 0, and {n} is negative")),
        Some(n) => match n.to_i64().filter(|n| *n < 1 << 32) {
            Some(n) => Ok(Some(n as usize)),
            None => cx.refuse(Kind::Budget, format!("{name} of a number as large as this would take too long")),
        },
        None => not_whole(cx, e).map(|_| None),
    }
}
fn choose(cx: &Cx, n: usize, k: usize) -> Result<Int, Stop> {
    let mut r = Int::ONE;
    for j in 1..=k.min(n - k) as i64 {
        cx.spend(2 + r.bits() as u64 / 32)?;
        r = &(&r * &Int::from(n as i64 + 1 - j)) / &Int::from(j);
    }
    Ok(r)
}
/// The Bernoulli numbers from 0 to `n`, by way of the tangent numbers.
fn bernoulli(cx: &Cx, n: usize) -> Result<Vec<Rat>, Stop> {
    let m = n / 2;
    let _room = cx.reserve(64 * n as u64 + (m as u64 * m as u64))?;
    // v[k] is the tangent number k + 1: 1, 2, 16, 272, ...
    let mut v = vec![Int::ONE];
    for k in 1..m {
        cx.spend(1 + v[k - 1].bits() as u64 / 64)?;
        v.push(&v[k - 1] * &Int::from(k as i64));
    }
    // The triangle of Knuth and Buckholtz, in which only small numbers are multiplied with.
    for k in 1..m {
        for j in k..m {
            cx.spend(2 + v[j].bits() as u64 / 32)?;
            let s = (j - k) as i64;
            v[j] = &(&Int::from(s) * &v[j - 1]) + &(&Int::from(s + 2) * &v[j]);
        }
    }
    let mut b = vec![Rat::zero(); n + 1];
    b[0] = Rat::one();
    if n > 0 {
        b[1] = Rat::frac(-1, 2);
    }
    for k in 1..=m {
        let t = &v[k - 1] * &Int::from(2 * k as i64 * if k % 2 == 1 { 1 } else { -1 });
        let p = Int::ONE.shl(2 * k);
        cx.spend(8 + p.bits() as u64)?;
        b[2 * k] = Rat::new(t, &p * &(&p - &Int::ONE));
    }
    Ok(b)
}
/// The Euler number `2m`, by way of the secant numbers 1, 1, 5, 61, ...
fn euler(cx: &Cx, m: usize) -> Result<Int, Stop> {
    let _room = cx.reserve(m as u64 * m as u64)?;
    let mut v = vec![Int::ONE];
    for k in 1..=m {
        cx.spend(1 + v[k - 1].bits() as u64 / 64)?;
        v.push(&v[k - 1] * &Int::from(k as i64));
    }
    for k in 1..=m {
        for j in k + 1..=m {
            cx.spend(2 + v[j].bits() as u64 / 32)?;
            let s = (j - k) as i64;
            v[j] = &(&Int::from(s) * &v[j - 1]) + &(&Int::from(s + 1) * &v[j]);
        }
    }
    let e = v.pop().unwrap();
    Ok(if m % 2 == 1 { -e } else { e })
}
type Next = dyn Fn(usize, usize, &Int, &Int) -> Int;
/// Row `n` of a triangle, as far as place `most`, from the numbers above (`up`) and to the left above (`left`).
fn stirling_row(cx: &Cx, n: usize, most: usize, next: &Next) -> Result<Vec<Int>, Stop> {
    let _room = cx.reserve(64 * most as u64)?;
    let mut v = vec![Int::ONE];
    for j in 1..=n {
        let mut new = Vec::with_capacity(v.len() + 1);
        for m in 0..=j.min(most) {
            let (up, left) = (v.get(m).cloned().unwrap_or_default(), if m > 0 { v[m - 1].clone() } else { Int::ZERO });
            cx.spend(4 + up.bits() as u64 / 32)?;
            new.push(next(j, m, &up, &left));
        }
        v = new;
    }
    v.resize(most + 1, Int::ZERO);
    Ok(v)
}
fn stirling(cx: &mut Cx, a: &[Expr], name: &str, next: fn(usize, usize, &Int, &Int) -> Int) -> R {
    let (Some(n), Some(m)) = (index(cx, &a[0], name)?, index(cx, &a[1], name)?) else { return Ok(Out::Same) };
    if m > n {
        return Ok(Out::Done(0.into()));
    }
    Ok(Out::Done(Expr::int(stirling_row(cx, n, m, &next)?.pop().unwrap())))
}

fn partitions(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(n) = a[0].as_i64() else { return not_whole(cx, &a[0]) };
    // How many parts there may be.
    let (mut least, mut most, mut step) = (0, i64::MAX, 1);
    match a.get(1) {
        Some(k) if !k.is(sym::ALL) => {
            let v: Option<Vec<i64>> = if k.is_list() { (0..k.len()).map(|j| k.at(j)).collect() } else { Some(vec![k.clone()]) }.and_then(|v: Vec<Expr>| v.iter().map(|x| if x.is(sym::INFINITY) { Some(i64::MAX) } else { x.as_i64() }).collect());
            match v.as_deref() {
                Some([k0]) if k.is_list() => (least, most) = (*k0, *k0),
                Some([k]) => most = *k,
                Some([p, q]) => (least, most) = (*p, *q),
                Some([p, q, d]) if *d > 0 => (least, most, step) = (*p, *q, *d),
                None if cx.is_open(k) => return Ok(Out::Same),
                _ => return cx.refuse(Kind::Input, format!("{} does not say how many parts there may be", k.text(60).0)),
            }
        }
        _ => {}
    }
    let mut parts: Vec<i64> = match a.get(2) {
        Some(p) if !p.is(sym::ALL) => match p.is_list().then(|| (0..p.len()).map(|k| p.at(k)?.as_i64().filter(|x| *x > 0)).collect::<Option<Vec<_>>>()).flatten() {
            Some(v) => v,
            None => return cx.refuse(Kind::Unsupported, "The parts allowed are a list of positive whole numbers here"),
        },
        _ => {
            let _room = cx.reserve(8 * n.max(0) as u64)?;
            cx.spend(n.max(0) as u64)?;
            (1..=n).collect()
        }
    };
    parts.sort_unstable();
    parts.dedup();
    let wanted = match a.get(3).map(|m| m.as_i64()) {
        None => usize::MAX,
        Some(Some(m)) if m >= 0 => m as usize,
        _ => return cx.refuse(Kind::Unsupported, "The number of results is a whole number here"),
    };
    let mut out: Vec<Expr> = vec![];
    if n < 0 {
        return Ok(Out::Done(Expr::list(out)));
    }
    let mut rooms = vec![];
    // What is taken so far, as places in `parts` from the largest on, and what is left.
    let (mut taken, mut left): (Vec<usize>, i64) = (vec![], n);
    let mut next = parts.len();
    loop {
        cx.spend(8)?;
        if left == 0 && out.len() < wanted {
            let k = taken.len() as i64;
            if (least..=most).contains(&k) && (k - least) % step == 0 {
                cx.spend(4 + k as u64)?;
                if out.len() % 4096 == 0 {
                    rooms.push(cx.reserve(4096 * (64 + 8 * k as u64))?);
                }
                out.push(Expr::ints(taken.iter().map(|j| parts[*j]).collect()));
            }
        }
        // The next part: the largest one that fits, not above the last, if it can still come out.
        next = next.min(parts.partition_point(|p| *p <= left));
        let more = most.saturating_sub(taken.len() as i64);
        if next > 0 && more.saturating_mul(parts[next - 1]) < left {
            next = 0;
        }
        if left > 0 && next > 0 && out.len() < wanted {
            taken.push(next - 1);
            left -= parts[next - 1];
            continue;
        }
        let Some(j) = taken.pop() else { break };
        left += parts[j];
        next = j;
    }
    Ok(Out::Done(Expr::list(out)))
}
