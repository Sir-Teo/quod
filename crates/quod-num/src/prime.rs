//! Primality and factorization.
use crate::Int;

const SMALL: [u64; 13] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41];

fn mulmod(a: u64, b: u64, m: u64) -> u64 {
    (a as u128 * b as u128 % m as u128) as u64
}
fn strong_probable_prime(n: &Int, base: u64) -> bool {
    let one = Int::ONE;
    let n1 = n - &one;
    let mut s = 0;
    while !n1.bit(s) {
        s += 1;
    }
    let d = n1.shr(s);
    let mut x = Int::from(base).modpow(&d, n);
    if x == one || x == n1 {
        return true;
    }
    for _ in 1..s {
        x = (&x * &x).divrem(n).1;
        if x == n1 {
            return true;
        }
    }
    false
}
/// Is `n` below the bound under which our primality test is a theorem rather than a
/// strong heuristic? (Sorenson and Webster: 13 prime bases suffice below 3.3e24.)
pub fn is_provable_range(n: &Int) -> bool {
    *n < Int::parse("3317044064679887385961981").unwrap()
}
/// Deterministic below 3.3e24; above that, a strong probable-prime test with 13 bases.
pub fn is_prime(n: &Int) -> bool {
    if *n < Int::from(2) {
        return false;
    }
    for p in SMALL {
        let p = Int::from(p);
        if *n == p {
            return true;
        }
        if n.divrem(&p).1.is_zero() {
            return false;
        }
    }
    SMALL.iter().all(|&b| strong_probable_prime(n, b))
}
fn rho64(n: u64) -> u64 {
    fn gcd(mut a: u64, mut b: u64) -> u64 {
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a
    }
    for c in 1.. {
        let f = |x: u64| ((mulmod(x, x, n) as u128 + c as u128) % n as u128) as u64;
        let (mut x, mut y, mut d) = (2, 2, 1);
        while d == 1 {
            // Batch the gcds.
            let (sx, sy) = (x, y);
            let mut q = 1u64;
            for _ in 0..128 {
                x = f(x);
                y = f(f(y));
                let nq = mulmod(q, x.abs_diff(y), n);
                if nq == 0 {
                    q = 0;
                    break;
                }
                q = nq;
            }
            d = gcd(q, n);
            if d == n || q == 0 {
                (x, y, d) = (sx, sy, 1);
                while d == 1 {
                    x = f(x);
                    y = f(f(y));
                    d = gcd(x.abs_diff(y), n);
                }
            }
        }
        if d != n {
            return d;
        }
    }
    unreachable!()
}
fn rho_big(n: &Int, limit: u64) -> Option<Int> {
    for c in 1..4u64 {
        let c = Int::from(c);
        let f = |x: &Int| (x * x + &c).divrem(n).1;
        let (mut x, mut y) = (Int::from(2), Int::from(2));
        let mut q = Int::ONE;
        for i in 1..limit {
            x = f(&x);
            y = f(&f(&y));
            q = (&q * &(&x - &y).abs()).divrem(n).1;
            if i % 64 == 0 || q.is_zero() {
                let g = q.gcd(n);
                if g == *n || q.is_zero() {
                    break;
                }
                if !g.is_one() {
                    return Some(g);
                }
            }
        }
    }
    None
}
/// Prime factorization of |n| as (prime, exponent) pairs. The flag is false when a large
/// composite cofactor could not be split within the work limit.
pub fn factor(n: &Int) -> (Vec<(Int, u32)>, bool) {
    let mut n = n.abs();
    let mut out: Vec<(Int, u32)> = vec![];
    let mut complete = true;
    if n.is_zero() {
        return (vec![(Int::ZERO, 1)], true);
    }
    let mut push = |p: Int, k: u32| match out.iter_mut().find(|(q, _)| *q == p) {
        Some(e) => e.1 += k,
        None => out.push((p, k)),
    };
    let mut p = 2u64;
    while p < 2000 && !n.is_one() {
        let pi = Int::from(p);
        loop {
            let (q, r) = n.divrem(&pi);
            if !r.is_zero() {
                break;
            }
            push(pi.clone(), 1);
            n = q;
        }
        p += if p == 2 { 1 } else { 2 };
    }
    let mut stack = vec![n];
    while let Some(m) = stack.pop() {
        if m.is_one() {
            continue;
        }
        if is_prime(&m) {
            push(m, 1);
            continue;
        }
        let r = m.root(2);
        if &r * &r == m {
            stack.push(r.clone());
            stack.push(r);
            continue;
        }
        let d = match m.to_u64() {
            Some(v) => Some(Int::from(rho64(v))),
            None => rho_big(&m, 400_000),
        };
        match d {
            Some(d) => {
                stack.push(&m / &d);
                stack.push(d);
            }
            None => {
                complete = false;
                push(m, 1);
            }
        }
    }
    out.sort();
    (out, complete)
}
pub fn next_prime(n: &Int) -> Int {
    let mut m = n + &Int::ONE;
    while !is_prime(&m) {
        m = m + Int::ONE;
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn primes() {
        let count = (0..10000i64).filter(|&n| is_prime(&Int::from(n))).count();
        assert_eq!(count, 1229);
        assert!(is_prime(&(Int::ONE.shl(127) - Int::ONE)));
        assert!(!is_prime(&Int::from(3215031751i64))); // strong pseudoprime to 2, 3, 5, 7
    }
    #[test]
    fn factoring() {
        for n in ["600851475143", "18446744073709551615", "100000000006900000000117", "1000000016000000063"] {
            let n = Int::parse(n).unwrap();
            let (f, ok) = factor(&n);
            assert!(ok, "{n}");
            assert_eq!(f.iter().fold(Int::ONE, |a, (p, k)| a * p.pow(*k as u64)), n);
            assert!(f.iter().all(|(p, _)| is_prime(p)));
        }
    }
}
