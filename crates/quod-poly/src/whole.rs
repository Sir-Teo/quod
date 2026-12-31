//! Polynomials in one variable with whole coefficients, lowest power first and trimmed: products by one product of long
//! integers, common divisors modulo primes.
use crate::modp::{big_prime, Crt};
use quod_num::{work, Int};

pub type Z = Vec<Int>;

pub(crate) fn trim(a: &mut Z) {
    while a.last().is_some_and(Int::is_zero) {
        a.pop();
    }
}
pub(crate) fn bits(a: &[Int]) -> usize {
    a.iter().map(Int::bits).max().unwrap_or(0)
}
/// The product. Longer ones are read off one product of integers: the values at a power of 2^64 beyond twice every
/// coefficient of the result (Kronecker 1882). `None`: the budget is gone.
pub fn mul(a: &[Int], b: &[Int]) -> Option<Z> {
    if a.is_empty() || b.is_empty() {
        return Some(vec![]);
    }
    let (n, x, y) = (a.len().min(b.len()), bits(a), bits(b));
    if n < 6 {
        work::spend((a.len() * b.len()) as u64 * (4 + Int::mul_cost(x as u64 / 64 + 1, y as u64 / 64 + 1))).then_some(())?;
        let mut r = vec![Int::ZERO; a.len() + b.len() - 1];
        for (i, x) in a.iter().enumerate().filter(|x| !x.1.is_zero()) {
            for (j, y) in b.iter().enumerate() {
                r[i + j] = &r[i + j] + &(x * y);
            }
        }
        return Some(r);
    }
    let room = (x + y + (usize::BITS - n.leading_zeros()) as usize + 1) / 64 + 1;
    let mut r = Int::joined(a, room).try_mul(&Int::joined(b, room))?.split(room, a.len() + b.len() - 1);
    trim(&mut r);
    Some(r)
}
/// The quotient, if `b` divides `a` with whole coefficients.
pub fn divide(a: &[Int], b: &[Int]) -> Option<Z> {
    let (lead, least) = (b.last()?, b.iter().position(|c| !c.is_zero())?);
    if a.is_empty() {
        return Some(vec![]);
    }
    if a.len() < b.len() || a[..least].iter().any(|c| !c.is_zero()) || least == 0 && !a[0].try_divrem(&b[0])?.1.is_zero() {
        return None;
    }
    let (mut r, mut q) = (a.to_vec(), vec![Int::ZERO; a.len() - b.len() + 1]);
    let one = 4 + Int::mul_cost(bits(a) as u64 / 64 + 1, bits(b) as u64 / 64 + 1);
    for i in (0..q.len()).rev() {
        let (c, m) = if lead.is_one() { (r[i + b.len() - 1].clone(), Int::ZERO) } else { r[i + b.len() - 1].try_divrem(lead)? };
        if !m.is_zero() {
            return None;
        }
        if !c.is_zero() {
            work::spend(b.len() as u64 * one).then_some(())?;
            for (x, y) in r[i..].iter_mut().zip(b) {
                *x = &*x - &(&c * y);
            }
        }
        q[i] = c;
    }
    r[..b.len() - 1].iter().all(Int::is_zero).then_some(q)
}
/// Divided by the greatest common divisor of the coefficients, the leading one positive.
pub fn primitive(a: &[Int]) -> Option<Z> {
    let mut g = Int::ZERO;
    for c in a.iter().rev() {
        g = g.try_gcd(c)?;
        if g.is_one() {
            break;
        }
    }
    let g = if a.last().is_some_and(Int::is_neg) { -g } else { g };
    if g.is_one() || g.is_zero() { Some(a.to_vec()) } else { a.iter().map(|c| Some(c.try_divrem(&g)?.0)).collect() }
}
/// The greatest common divisor of two that are primitive and of positive degree, primitive with a positive leading
/// coefficient (Brown 1971). Modulo a prime that divides neither leading coefficient its degree is at least the true one, so
/// a candidate of this degree that divides both is the greatest one. `None`: the budget is gone.
pub fn gcd(a: &[Int], b: &[Int]) -> Option<Z> {
    let lead = a.last()?.try_gcd(b.last()?)?;
    let each = ((a.len() + b.len()) * 4 + a.len() * b.len()) as u64 + a.iter().chain(b).map(|c| c.bits() as u64 / 32).sum::<u64>();
    let mut best: Option<(usize, Crt)> = None;
    for i in 0.. {
        work::spend(each).then_some(())?;
        let f = big_prime(i);
        let (x, y) = (f.poly(a), f.poly(b));
        if x.len() != a.len() || y.len() != b.len() {
            continue;
        }
        let g = f.gcd(&x, &y);
        if g.len() == 1 {
            return Some(vec![Int::ONE]);
        }
        let mut g = f.scale(&g, f.int(&lead));
        g.resize(g.len().max(1), 0);
        match &mut best {
            Some((n, _)) if *n < g.len() => continue,
            Some((n, crt)) if *n == g.len() => {
                if !crt.push(&f, &g) {
                    continue;
                }
                // Nothing changed: probably these are the coefficients
                let g = primitive(&crt.v)?;
                if divide(a, &g).is_some() && divide(b, &g).is_some() {
                    return Some(g);
                }
                work::spend(1).then_some(())?;
            }
            _ => {
                let mut crt = Crt::new(g.len());
                crt.push(&f, &g);
                best = Some((g.len(), crt));
            }
        }
    }
    None
}
#[cfg(test)]
mod tests {
    use super::*;
    fn random(seed: &mut u64, n: usize, words: usize) -> Z {
        let mut next = || {
            *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            Int::from((*seed >> 2) as i64) - Int::from(1i64 << 61)
        };
        let mut r: Z = (0..n).map(|_| (0..words).fold(Int::ZERO, |a, _| a.shl(62) + next())).collect();
        if n > 2 {
            r[n / 2] = Int::ZERO;
        }
        trim(&mut r);
        r
    }
    fn school(a: &Z, b: &Z) -> Z {
        let mut r = vec![Int::ZERO; a.len() + b.len()];
        for (i, x) in a.iter().enumerate() {
            for (j, y) in b.iter().enumerate() {
                r[i + j] = &r[i + j] + &(x * y);
            }
        }
        trim(&mut r);
        r
    }
    #[test]
    fn products_divisions_and_divisors() {
        let mut seed = 3;
        for n in 2..24 {
            for words in [1, 2, 5] {
                let (a, b, c) = (random(&mut seed, n, words), random(&mut seed, 25 - n, 1), random(&mut seed, 1 + n / 2, words));
                let (x, y) = (mul(&a, &c).unwrap(), mul(&b, &c).unwrap());
                assert_eq!(x, school(&a, &c));
                assert_eq!(divide(&x, &c).as_ref(), Some(&a));
                let mut off = x.clone();
                off[0] = &off[0] + &Int::ONE;
                assert_eq!(divide(&off, &c).is_some(), c.len() == 1 && c[0].abs().is_one());
                let g = gcd(&primitive(&x).unwrap(), &primitive(&y).unwrap()).unwrap();
                assert_eq!(g, primitive(&c).unwrap(), "random cofactors are coprime");
            }
        }
        // Small numbers: extreme values of every sign fill their places
        for k in [62, 63, 64, 126, 127, 128] {
            let a: Z = (0..9).map(|i| if i % 2 == 0 { Int::ONE.shl(k) } else { -Int::ONE.shl(k) }).collect();
            assert_eq!(mul(&a, &a).unwrap(), school(&a, &a));
        }
    }
}
