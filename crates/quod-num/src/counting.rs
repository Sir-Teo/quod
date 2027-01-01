//! Numbers that are known by their prime factors, and how many primes there are. Everything here is charged to the meter and
//! gives `None` when the budget is gone.
use crate::{prime, work, Int};

/// The product of numbers of one word, cut in halves so that the long products are few and even.
fn product(v: &[u64]) -> Option<Int> {
    if v.len() <= 8 {
        return Some(v.iter().fold(Int::ONE, |p, x| p * Int::from(*x)));
    }
    let (a, b) = v.split_at(v.len() / 2);
    product(a)?.try_mul(&product(b)?)
}
/// The product of p^e over these pairs, put together in words first.
fn from_factors(v: impl Iterator<Item = (u64, u64)>) -> Option<Int> {
    let (mut words, mut w) = (vec![], 1u64);
    for (p, e) in v {
        for _ in 0..e {
            w = w.checked_mul(p).unwrap_or_else(|| {
                words.push(w);
                p
            });
        }
    }
    words.push(w);
    work::spend(words.len() as u64 * 16).then_some(())?;
    product(&words)
}
fn primes(n: u64) -> Option<Vec<u64>> {
    work::spend(n).then(|| prime::primes_upto(n))
}
/// n!, as (n/2)!^2 times what is left, whose prime factors are known: a prime p is in it once for every power p^i for which
/// n / p^i is odd (Luschny's "prime swing").
pub(crate) fn factorial(n: u64) -> Option<Int> {
    fn odd_part(n: u64, primes: &[u64]) -> Option<Int> {
        if n < 3 {
            return Some(Int::ONE);
        }
        let half = odd_part(n / 2, primes)?;
        let odd = primes[1..].iter().take_while(|p| **p <= n).map(|&p| {
            let (mut q, mut e) = (n / p, 0);
            while q > 0 {
                (q, e) = (q / p, e + q % 2);
            }
            (p, e)
        });
        half.try_mul(&half)?.try_mul(&from_factors(odd)?)
    }
    if n < 100 {
        return product(&(2..=n).collect::<Vec<_>>());
    }
    Some(odd_part(n, &primes(n)?)?.shl((n - n.count_ones() as u64) as usize))
}
/// n over k for whole numbers n >= 0 and 0 <= k <= n.
pub(crate) fn binomial(n: &Int, k: u64) -> Option<Int> {
    let small = n.to_u64().filter(|n| *n < 1 << 32);
    if let Some(n) = small {
        let k = k.min(n - k);
        if k > 200 && n / 32 < k {
            // p is in it as often as something is carried when k and n - k are added in base p (Kummer)
            let v = primes(n)?;
            return from_factors(v.into_iter().map(|p| {
                let (mut a, mut b, mut e, mut carry) = (k, n - k, 0, 0);
                while a > 0 || b > 0 || carry > 0 {
                    carry = (a % p + b % p + carry >= p) as u64;
                    (a, b, e) = (a / p, b / p, e + carry);
                }
                (p, e)
            }));
        }
    }
    fn falling(n: &Int, from: u64, to: u64) -> Option<Int> {
        if to - from <= 4 {
            return Some((from..to).fold(Int::ONE, |p, i| p * (n - &Int::from(i))));
        }
        let m = from + (to - from) / 2;
        falling(n, from, m)?.try_mul(&falling(n, m, to)?)
    }
    work::spend(k.saturating_mul(4)).then_some(())?;
    Some(falling(n, 0, k)?.try_divrem(&factorial(k)?)?.0)
}
/// How many primes there are up to n, without finding them: about n^(3/4) steps. The sieve of Eratosthenes is followed on
/// the numbers n / i alone (Lucy's form of Legendre's and Meissel's count), and after the primes up to the fourth root of n
/// the numbers left with two prime factors are counted at once.
pub fn prime_count(n: u64) -> Option<u64> {
    if n < 3 {
        return Some((n == 2) as u64);
    }
    // Remainders of about 10^14 would take half a minute
    if n > 100_000_000_000_000 {
        return None;
    }
    let root = Int::from(n).root(2).to_u64().expect("shorter than n") as usize;
    let half = |x: usize| (x - 1) / 2;
    // small[i]: the odd numbers from 3 to 2 i + 1 that are left. rough: the odd numbers left up to the root, and large:
    // as small, up to n / rough
    let mut small: Vec<u32> = (0..root.div_ceil(2) as u32).collect();
    let mut rough: Vec<u32> = (0..root.div_ceil(2) as u32).map(|i| 2 * i + 1).collect();
    let mut large: Vec<u64> = rough.iter().map(|r| (n / *r as u64 - 1) / 2).collect();
    let mut gone = vec![false; root + 1];
    let mut found = 0usize;
    for p in (3..=root).step_by(2) {
        if (p as u64).pow(2).saturating_mul((p as u64).pow(2)) > n {
            break;
        }
        if gone[p] {
            continue;
        }
        work::spend(8 * rough.len() as u64 + root as u64).then_some(())?;
        gone[p] = true;
        (p * p..=root).step_by(2 * p).for_each(|i| gone[i] = true);
        let mut left = 0;
        for k in 0..rough.len() {
            let i = rough[k] as usize;
            if gone[i] {
                continue;
            }
            let d = i * p;
            let fewer = if d <= root { large[small[d / 2] as usize - found] } else { small[half((n / d as u64) as usize)] as u64 };
            large[left] = large[k] - fewer + found as u64;
            rough[left] = i as u32;
            left += 1;
        }
        rough.truncate(left);
        large.truncate(left);
        let mut i = half(root) as isize;
        let mut j = (root / p - 1) | 1;
        while j >= p {
            let c = small[j / 2] - found as u32;
            let e = (j * p / 2) as isize;
            while i >= e {
                small[i as usize] -= c;
                i -= 1;
            }
            j -= 2;
        }
        found += 1;
    }
    let s = rough.len();
    let mut total = large[0] as i128 + ((s + 2 * found) as i128 - 2) * (s as i128 - 1) / 2;
    total -= large[1..].iter().map(|x| *x as i128).sum::<i128>();
    for l in 1..s {
        let q = rough[l] as u64;
        let m = n / q;
        let e = small[half((m / q) as usize)] as usize - found;
        if e < l + 1 {
            break;
        }
        work::spend(8 * (e - l) as u64).then_some(())?;
        let t: u64 = rough[l + 1..=e].iter().map(|r| small[half((m / *r as u64) as usize)] as u64).sum();
        total += t as i128 - ((e - l) * (found + l - 1)) as i128;
    }
    Some(total as u64 + 1)
}
/// The primes in [from, to], by the primes up to the root of `to`.
pub fn primes_between(from: u64, to: u64) -> Option<Vec<u64>> {
    if to < 2 || from > to {
        return Some(vec![]);
    }
    let from = from.max(2);
    let root = Int::from(to).root(2).to_u64().expect("shorter than it");
    work::spend(4 * (to - from + 1)).then_some(())?;
    let mut gone = vec![false; (to - from + 1) as usize];
    for p in primes(root)? {
        let first = (p * p).max(from.div_ceil(p) * p);
        (first..=to).step_by(p as usize).for_each(|k| gone[(k - from) as usize] = true);
    }
    Some(gone.iter().enumerate().filter(|(_, g)| !**g).map(|(i, _)| from + i as u64).collect())
}
/// The k-th prime, from an estimate that is off by about the root, the count up to there, and the primes in between.
pub fn nth_prime(k: u64) -> Option<u64> {
    if k == 0 {
        return None;
    }
    if k < 100_000 {
        // The k-th prime is below k (ln k + ln ln k) from the sixth on
        let l = (k.max(2) as f64).ln();
        return primes((k as f64 * (l + l.max(1.0).ln()) + 20.0) as u64)?.get(k as usize - 1).copied();
    }
    // li x = gamma + ln ln x + the sum of (ln x)^i / (i i!)
    let li = |x: f64| {
        let l = x.ln();
        let (mut t, mut s) = (1.0, 0.577_215_664_901_532_9 + l.ln());
        for i in 1..200 {
            t *= l / i as f64;
            s += t / i as f64;
        }
        s
    };
    let mut x = k as f64 * (k as f64).ln();
    for _ in 0..8 {
        x -= (li(x) - li(x.sqrt()) / 2.0 - k as f64) * x.ln();
    }
    let mut at = x as u64;
    let mut have = prime_count(at)?;
    let step = 1 << 20;
    while have < k {
        let v = primes_between(at + 1, at + step)?;
        if have + v.len() as u64 >= k {
            return Some(v[(k - have) as usize - 1]);
        }
        (at, have) = (at + step, have + v.len() as u64);
    }
    loop {
        let v = primes_between(at.saturating_sub(step) + 1, at)?;
        let before = have - v.len() as u64;
        if before < k {
            return Some(v[(k - before) as usize - 1]);
        }
        (at, have) = (at - step, before);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn factorials_and_binomials() {
        let mut f = Int::ONE;
        for n in 0..700u64 {
            if n > 0 {
                f = f * Int::from(n);
            }
            assert_eq!(factorial(n), Some(f.clone()), "{n}");
        }
        // Pascal's row, and its symmetry
        for n in [0u64, 1, 5, 60, 401, 900, 6500] {
            let mut c = Int::ONE;
            for k in 0..=n {
                if n < 1000 || k % 97 == 0 || k < 250 {
                    assert_eq!(binomial(&Int::from(n), k), Some(c.clone()), "{n} {k}");
                }
                c = &(&c * &Int::from(n - k)) / &Int::from(k + 1);
            }
        }
        let long = Int::from(10).pow(30);
        assert_eq!(binomial(&long, 3), Some(&(&(&long * &(&long - &Int::ONE)) * &(&long - &Int::from(2))) / &Int::from(6)));
        assert!(work::limited(10_000, || factorial(1_000_000).is_none() && binomial(&Int::from(1_000_000), 400_000).is_none() && prime_count(1 << 40).is_none()).0);
    }
    #[test]
    fn counting_primes() {
        let all = prime::primes_upto(200_000);
        let mut k = 0;
        for n in 0..200_000u64 {
            k += (all.get(k) == Some(&n)) as usize;
            if n < 3000 || n % 997 == 0 || all[k.saturating_sub(1)] == n && n % 5 == 0 {
                assert_eq!(prime_count(n), Some(k as u64), "{n}");
            }
        }
        // Squares and fourth powers of primes are where one off would show
        for p in [11u64, 13, 31, 37, 59] {
            for n in [p * p - 1, p * p, p * p + 1, p.pow(3), p.pow(4) - 1, p.pow(4), p.pow(4) + 1] {
                assert_eq!(prime_count(n), Some(primes_between(2, n).unwrap().len() as u64), "{n}");
            }
        }
        for (n, c) in [(10_000_000, 664_579), (1_000_000_000, 50_847_534), (100_000_000_000, 4_118_054_813)] {
            assert_eq!(prime_count(n), Some(c));
        }
        for (k, p) in [(1, 2), (2, 3), (6, 13), (99_999, 1_299_689), (100_000, 1_299_709), (100_001, 1_299_721), (1_000_000, 15_485_863), (1_000_000_000, 22_801_763_489)] {
            assert_eq!(nth_prime(k), Some(p), "{k}");
        }
        assert_eq!(primes_between(90, 113).unwrap(), [97, 101, 103, 107, 109, 113]);
    }
}
