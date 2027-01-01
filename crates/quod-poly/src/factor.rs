//! Factorization over the rationals: Yun squarefree decomposition, then Zassenhaus
//! (modular factorization, Hensel lifting, recombination). With several variables, one of
//! them is set to a large number, and the factors are read off the digits of theirs.
use crate::modp::{Fp, P};
use crate::whole::{self, Z};
use crate::Poly;
use quod_num::{prime, work, Int, Rat};

/// Squarefree decomposition with respect to `v` of a polynomial primitive in `v`.
pub fn squarefree(f: &Poly, v: usize) -> Vec<(Poly, u32)> {
    let mut out = vec![];
    let df = f.derivative(v);
    let mut c = f.gcd(&df);
    let mut w = f.div_exact(&c).unwrap();
    let mut i = 1;
    while w.degree(v) > 0 {
        let y = w.gcd(&c);
        let z = w.div_exact(&y).unwrap();
        if z.degree(v) > 0 {
            out.push((z.primitive().1, i));
        }
        c = c.div_exact(&y).unwrap();
        w = y;
        i += 1;
    }
    out
}
/// A constant and irreducible integer-primitive factors with multiplicities. A factor the search could not finish with is
/// kept whole; `factor_full` says so.
pub fn factor(f: &Poly) -> (Rat, Vec<(Poly, u32)>) {
    let (c, fs, _) = factor_full(f);
    (c, fs)
}
/// Like `factor`, and also whether every factor is known to be irreducible: false when a search
/// hit its limit and a factor that may still be reducible was kept whole.
pub fn factor_full(f: &Poly) -> (Rat, Vec<(Poly, u32)>, bool) {
    if f.is_zero() {
        return (Rat::zero(), vec![], true);
    }
    let (mut out, mut full): (Vec<(Poly, u32)>, bool) = (vec![], true);
    // Pull out monomials first.
    let m = f.monomial_content();
    let mut g = f.div_exact(&Poly::term(m.clone(), Rat::one())).unwrap();
    for (i, &e) in m.iter().enumerate() {
        if e > 0 {
            out.push((Poly::var(i), e));
        }
    }
    while g.as_constant().is_none() {
        let v = (0..g.nvars()).find(|&v| g.has_var(v)).unwrap();
        let mut c = Poly::zero();
        for k in g.coeffs(v) {
            c = c.gcd(&k);
        }
        let pp = g.div_exact(&c).unwrap();
        for (p, k) in squarefree(&pp, v) {
            let (parts, all) = irreducibles(&p);
            full &= all;
            out.extend(parts.into_iter().map(|q| (q, k)));
        }
        g = c;
    }
    out.sort_by(|a, b| {
        let d = |p: &Poly| p.terms().map(|(m, _)| m.iter().sum::<u32>()).max().unwrap_or(0);
        d(&a.0).cmp(&d(&b.0)).then(a.0.len().cmp(&b.0.len())).then_with(|| a.0.terms().rev().cmp(b.0.terms().rev()))
    });
    // The remaining constant follows from comparing leading coefficients.
    let lead = out.iter().fold(Rat::one(), |a, (p, k)| a * p.lead().unwrap().1.pow(*k as i64));
    (f.lead().unwrap().1 / &lead, out, full)
}
/// The irreducible factors, and whether they are known to be so.
fn irreducibles(f: &Poly) -> (Vec<Poly>, bool) {
    let vars: Vec<usize> = (0..f.nvars()).filter(|&v| f.has_var(v)).collect();
    if vars.len() == 1 {
        let v = vars[0];
        let cs: Vec<Int> = f.primitive().1.univariate(v).unwrap().iter().map(|c| c.num().clone()).collect();
        let (fs, full) = factor_whole(&cs);
        return (fs.iter().map(|g| Poly::from_univariate(&g.iter().cloned().map(Rat::from).collect::<Vec<_>>(), v)).collect(), full);
    }
    // Linear in some variable and primitive in it: already irreducible.
    for &v in &vars {
        if f.degree(v) == 1 {
            let c = f.coeffs(v);
            if c[0].gcd(&c[1]).is_one() {
                return (vec![f.clone()], true);
            }
        }
    }
    by_value(f, &vars).or_else(|| kronecker(f, &vars)).unwrap_or_else(|| (vec![f.clone()], false))
}
/// The factors of `f`, primitive in the first variable, from those of its value at a large number for the last one. The value
/// has more factors than `f` for few numbers only.
fn by_value(f: &Poly, vars: &[usize]) -> Option<(Vec<Poly>, bool)> {
    let f = f.primitive().1;
    let lc = f.lc(vars[0]);
    let height = |p: &Poly| p.terms().map(|(_, c)| c.num().abs()).max().unwrap_or(Int::ONE);
    // The coefficients of all factors together are below E^degrees times those of `f` (Gelfond), and `lc` comes on top.
    let degrees: u32 = vars.iter().map(|&v| f.degree(v)).sum();
    let bound = &(&height(&f) * &height(&lc)) * &Int::from(lc.len() as i64);
    let safe = (&bound * &Int::from(3).pow(degrees as u64)).shl(1) + Int::from(29);
    // Smaller numbers mostly do.
    let small = height(&f).shl(3) + Int::from(29);
    let next = |x: &Int| &(x * &Int::from(73794)) / &Int::from(27011);
    let tries = [small.clone(), next(&small), next(&next(&small))].into_iter().filter(|x| *x < safe).map(|x| (x, false));
    let mut best: Option<(Vec<Poly>, bool)> = None;
    for (x, sure) in tries.chain([(safe.clone(), true), (next(&safe), true)]) {
        if let Some((fs, full, matched)) = at_value(&f, &lc, vars, &x) {
            // As many factors as the value has: each of them is irreducible.
            if matched {
                return Some((fs, full));
            }
            if sure && best.as_ref().is_none_or(|b| fs.len() < b.0.len()) {
                best = Some((fs, full));
            }
        }
        if !work::spend(1) {
            return None;
        }
    }
    best
}
/// The factors, whether those of the value were known to be irreducible, and whether there were as many.
fn at_value(f: &Poly, lc: &Poly, vars: &[usize], x: &Int) -> Option<(Vec<Poly>, bool, bool)> {
    let (v, w) = (vars[0], *vars.last()?);
    let digits = (f.degree(w) + lc.degree(w)) as usize;
    if x.bits() * (digits + 1) > 60_000 || !work::spend(1000) {
        return None;
    }
    let g = f.at(w, x)?;
    if g.degree(v) != f.degree(v) {
        return None;
    }
    let (_, fs, full) = factor_full(&g);
    let fs: Vec<(Poly, u32)> = fs.into_iter().filter(|p| p.0.has_var(v)).collect();
    if fs.len() > 16 || fs.iter().any(|p| p.1 != 1) {
        return None;
    }
    let mut pieces: Vec<Poly> = fs.into_iter().map(|p| p.0).collect();
    let (top, many) = (lc.at(w, x)?, pieces.len());
    let (mut rest, mut out, mut size) = (f.clone(), vec![], 1);
    while size * 2 <= pieces.len() {
        let mut found = None;
        for s in subsets(pieces.len(), size) {
            let mut h = s[1..].iter().try_fold(pieces[s[0]].clone(), |a, &i| a.try_mul(&pieces[i]))?;
            // The factor times the rest of the leading coefficient.
            let Some(k) = top.try_div(&h.lc(v)) else { continue };
            h = h.try_mul(&k)?;
            if h.terms().any(|(_, c)| !c.is_int()) {
                continue;
            }
            let Some(g) = h.unfold(w, x, digits) else { continue };
            let c = g.content_in(v)?;
            let g = g.try_div(&c)?.primitive().1;
            if let Some(q) = rest.try_div(&g) {
                found = Some((s, g, q));
                break;
            }
        }
        if !work::spend(1) {
            return None;
        }
        match found {
            Some((s, g, q)) => {
                out.push(g);
                rest = q.primitive().1;
                let mut i = 0;
                pieces.retain(|_| {
                    i += 1;
                    !s.contains(&(i - 1))
                });
            }
            None => size += 1,
        }
    }
    out.push(rest);
    let matched = out.len() == many;
    Some((out, full, matched))
}
fn kronecker(f: &Poly, vars: &[usize]) -> Option<(Vec<Poly>, bool)> {
    let d = vars.iter().map(|&v| f.degree(v)).max()? as u64 + 1;
    let top: u64 = vars.iter().enumerate().map(|(i, &v)| f.degree(v) as u64 * d.pow(i as u32)).sum();
    if top > 400 {
        return None;
    }
    let image = |g: &Poly| {
        let mut cs = vec![Rat::zero(); top as usize + 1];
        for (m, c) in g.terms() {
            let e: u64 = vars.iter().enumerate().map(|(i, &v)| *m.get(v).unwrap_or(&0) as u64 * d.pow(i as u32)).sum();
            cs[e as usize] = &cs[e as usize] + c;
        }
        Poly::from_univariate(&cs, 0)
    };
    let back = |g: &Poly| {
        let mut r = Poly::zero();
        for (m, c) in g.terms() {
            let mut e = *m.first().unwrap_or(&0) as u64;
            let mut n = vec![0; vars.last().unwrap() + 1];
            for &v in vars {
                n[v] = (e % d) as u32;
                e /= d;
            }
            r = r.add(&Poly::term(n, c.clone()));
        }
        r
    };
    let mut pieces = vec![];
    let (_, fs, full) = factor_full(&image(f));
    for (p, k) in fs {
        for _ in 0..k {
            pieces.push(p.clone());
        }
    }
    if pieces.len() > 16 {
        return None;
    }
    let (mut rest, mut out) = (f.primitive().1, vec![]);
    let mut size = 1;
    while size * 2 <= pieces.len() {
        let mut found = false;
        for mask in subsets(pieces.len(), size) {
            let cand = mask.iter().fold(Poly::one(), |a, &i| a.mul(&pieces[i]));
            let g = back(&cand).primitive().1;
            if g.as_constant().is_none() {
                if let Some(q) = rest.div_exact(&g) {
                    out.push(g);
                    rest = q.primitive().1;
                    let mut i = 0;
                    pieces.retain(|_| {
                        i += 1;
                        !mask.contains(&(i - 1))
                    });
                    found = true;
                    break;
                }
            }
        }
        if !found {
            size += 1;
        }
    }
    if rest.as_constant().is_none() {
        out.push(rest);
    }
    Some((out, full))
}
fn subsets(n: usize, k: usize) -> impl Iterator<Item = Vec<usize>> {
    let mut idx: Option<Vec<usize>> = if k <= n { Some((0..k).collect()) } else { None };
    std::iter::from_fn(move || {
        let cur = idx.clone()?;
        let mut nx = cur.clone();
        let mut i = k;
        idx = loop {
            if i == 0 {
                break None;
            }
            i -= 1;
            if nx[i] < n - k + i {
                nx[i] += 1;
                for j in i + 1..k {
                    nx[j] = nx[j - 1] + 1;
                }
                break Some(nx);
            }
        };
        Some(cur)
    })
}

// ---------- integer polynomials, lowest degree first ----------
/// Symmetric residues modulo m.
fn symmetric(a: &[Int], m: &Int) -> Z {
    let half = m.shr(1);
    let mut r: Z = a
        .iter()
        .map(|c| {
            let x = c.div_floor(m).1;
            if x > half { x - m } else { x }
        })
        .collect();
    whole::trim(&mut r);
    r
}
/// The factors of x^n - 1 and x^n + 1: cyclotomic polynomials.
fn roots_of_unity(f: &[Int]) -> Option<Vec<Z>> {
    let n = f.len() - 1;
    if !f[n].is_one() || !f[0].abs().is_one() || f[1..n].iter().any(|c| !c.is_zero()) {
        return None;
    }
    let m = if f[0].is_neg() { n } else { 2 * n };
    // The product of x^d - 1 over divisors, each up or down, one prime after the other.
    let one = |d: usize| {
        let mut parts = vec![(d, true)];
        let (mut rest, mut p) = (d, 2);
        while rest > 1 {
            if rest % p == 0 {
                while rest % p == 0 {
                    rest /= p;
                }
                parts.extend(parts.clone().into_iter().map(|(k, up)| (k / p, !up)));
            }
            p += 1;
        }
        parts.sort_by_key(|x| (!x.1, x.0));
        let mut a = vec![Int::ONE];
        for (k, up) in parts {
            if !work::spend(4 * (a.len() + k) as u64) {
                return None;
            }
            if up {
                let mut b = vec![Int::ZERO; a.len() + k];
                for (i, c) in a.iter().enumerate() {
                    b[i] = &b[i] - c;
                    b[i + k] = &b[i + k] + c;
                }
                a = b;
            } else {
                for i in 0..a.len() - k {
                    a[i] = if i < k { -&a[i] } else { &a[i - k] - &a[i] };
                }
                a.truncate(a.len() - k);
            }
        }
        Some(a)
    };
    (1..=m).filter(|d| m % d == 0 && (m == n || n % d != 0)).map(one).collect()
}
/// The two factors of `a x^2 + b x + c` if its discriminant is a square.
fn quadratic(a: &Int, b: &Int, c: &Int) -> Option<Vec<Z>> {
    let d = b * b - (a * c).shl(2);
    if d.is_neg() {
        return None;
    }
    let r = d.root(2);
    let two = a.shl(1);
    if &r * &r != d {
        return None;
    }
    [-&r, r].iter().map(|r| whole::primitive(&[b + r, two.clone()])).collect()
}
/// The sums of some of these degrees, as bits.
fn degrees(parts: impl Iterator<Item = usize>, n: usize) -> Vec<bool> {
    let mut can = vec![false; n + 1];
    can[0] = true;
    for d in parts {
        (d..=n).rev().for_each(|i| can[i] |= can[i - d]);
    }
    can
}
/// The irreducible factors, primitive and with positive leading coefficients, of a polynomial of positive degree that is
/// primitive and squarefree with a positive leading coefficient, and whether they are known to be irreducible: false when
/// the budget ran out.
pub fn factor_whole(f: &[Int]) -> (Vec<Z>, bool) {
    let n = f.len() - 1;
    if n <= 1 {
        return (vec![f.to_vec()], true);
    }
    if let Some(fs) = roots_of_unity(f) {
        return (fs, true);
    }
    if let [c, b, a] = f {
        return (quadratic(a, b, c).unwrap_or_else(|| vec![f.to_vec()]), true);
    }
    zassenhaus(f).unwrap_or_else(|| (vec![f.to_vec()], false))
}
fn zassenhaus(f: &[Int]) -> Option<(Vec<Z>, bool)> {
    let (n, lc) = (f.len() - 1, f.last()?.clone());
    // The degrees that a factor can have are sums of degrees of factors modulo each prime. The prime with the fewest
    // factors is the one to go on with.
    let mut can = vec![true; n + 1];
    let mut best: Option<(usize, Fp, Vec<(P, usize)>)> = None;
    let (mut p, mut tries) = (Int::from(1i64 << 30), 0);
    while tries < 4 {
        // A stopped computation knows nothing about the factors it has, nor that `f` is squarefree. If it is not, no
        // prime will do.
        work::spend((n * n) as u64 + 100).then_some(())?;
        p = prime::next_prime(&p).expect("primes of one word are always found");
        let q = Fp::new(p.to_u64()?);
        let g = q.poly(f);
        if g.len() != f.len() || q.gcd(&g, &q.deriv(&g)).len() != 1 {
            continue;
        }
        tries += 1;
        let groups = q.distinct_degree(&q.monic(&g))?;
        let all = || groups.iter().flat_map(|(h, d)| std::iter::repeat_n(*d, (h.len() - 1) / d));
        can.iter_mut().zip(degrees(all(), n)).for_each(|(x, y)| *x &= y);
        if can[1..n].iter().all(|x| !x) {
            return Some((vec![f.to_vec()], true));
        }
        let count = all().count();
        if best.as_ref().is_none_or(|b| count < b.0) {
            best = Some((count, q, groups));
        }
    }
    let (_, q, groups) = best?;
    let mut fs = vec![];
    for (h, d) in &groups {
        q.equal_degree(h, *d, &mut fs)?;
    }
    // Mignotte: any factor has coefficients below 2^n * |f|_2; double it for signs, times lc.
    let norm = f.iter().fold(Int::ZERO, |a, c| a + c * c).root(2) + Int::ONE;
    let bound = (norm * lc.abs()).shl(n + 1);
    let (mut k, mut pk, step) = (1u32, Int::from(q.p), Int::from(q.p));
    while pk <= bound {
        pk = &pk * &step;
        k += 1;
    }
    let mut lifted = vec![];
    lift(&symmetric(f, &pk), &fs, &q, k, &pk, &mut lifted)?;
    // Recombine modular factors into true ones, smallest subsets first.
    let (mut rest, mut out, mut size) = (f.to_vec(), vec![], 1);
    let (mut budget, mut full) = (400_000usize, true);
    let pair = 8 + Int::mul_cost(pk.bits() as u64 / 64 + 1, pk.bits() as u64 / 64 + 1);
    while size * 2 <= lifted.len() {
        let mut found = None;
        for s in subsets(lifted.len(), size) {
            budget = budget.saturating_sub(1);
            if budget == 0 || !work::spend(8) {
                full = false;
                break;
            }
            if !can[s.iter().map(|&i| lifted[i].len() - 1).sum::<usize>()] {
                continue;
            }
            if !work::spend(size as u64 * pair) {
                full = false;
                break;
            }
            let l = rest.last()?.clone();
            // Cheap filter on the constant term.
            let c0 = s.iter().fold(l.clone(), |a, &i| (&a * &lifted[i][0]).div_floor(&pk).1);
            let c0 = symmetric(&[c0], &pk).pop().unwrap_or(Int::ZERO);
            if c0.is_zero() || !(&l * &rest[0]).divrem(&c0).1.is_zero() {
                continue;
            }
            let g = s.iter().try_fold(vec![l], |a, &i| {
                work::spend(rest.len() as u64 * pair).then_some(())?;
                Some(symmetric(&whole::mul(&a, &lifted[i])?, &pk))
            });
            let Some(g) = g.and_then(|g| whole::primitive(&g)) else {
                full = false;
                break;
            };
            if let Some(q) = whole::divide(&rest, &g) {
                found = Some((s, g, q));
                break;
            }
        }
        match found {
            Some((s, g, q)) => {
                out.push(g);
                rest = q;
                let mut i = 0;
                lifted.retain(|_| {
                    i += 1;
                    !s.contains(&(i - 1))
                });
            }
            None => size += 1,
        }
    }
    if rest.len() > 1 {
        out.push(rest);
    }
    // A division that the budget stopped looks like one that did not come out even.
    Some((out, full && !work::stopped()))
}
/// The remainder of `a` by the monic `b` modulo m, and the quotient.
fn divided(a: &[Int], b: &[Int], m: &Int) -> Option<(Z, Z)> {
    let (mut r, top) = (a.to_vec(), b.len() - 1);
    let mut q = vec![Int::ZERO; (r.len() + 1).saturating_sub(b.len())];
    let words = m.bits() as u64 / 64 + 1;
    for i in (0..q.len()).rev() {
        let c = r[i + top].div_floor(m).1;
        if !c.is_zero() {
            work::spend(b.len() as u64 * (4 + Int::mul_cost(words, words))).then_some(())?;
            for (x, y) in r[i..i + top].iter_mut().zip(b) {
                *x = &*x - &(&c * y);
            }
        }
        q[i] = c;
    }
    r.truncate(top);
    Some((symmetric(&q, m), symmetric(&r, m)))
}
fn combined(a: &[Int], b: &[Int], minus: bool, m: &Int) -> Z {
    let zero = Int::ZERO;
    let at = |v: &[Int], i| -> Int { v.get(i).unwrap_or(&zero).clone() };
    symmetric(&(0..a.len().max(b.len())).map(|i| if minus { at(a, i) - at(b, i) } else { at(a, i) + at(b, i) }).collect::<Vec<_>>(), m)
}
/// The factors modulo p^k, monic, of f = lc * prod(fs) modulo p, by halves of the list, each step doubling the exponent (von
/// zur Gathen and Gerhard, Modern Computer Algebra, algorithm 15.10). `None`: the budget is gone.
fn lift(f: &Z, fs: &[P], p: &Fp, k: u32, pk: &Int, out: &mut Vec<Z>) -> Option<()> {
    if fs.len() == 1 {
        let inv = f.last()?.xgcd(pk).1;
        out.push(symmetric(&f.iter().map(|c| c * &inv).collect::<Vec<_>>(), pk));
        return Some(());
    }
    let (left, right) = fs.split_at(fs.len() / 2);
    let lc = p.int(f.last()?);
    let a = left.iter().fold(vec![lc], |a, b| p.pmul(&a, b));
    let b = right.iter().fold(vec![1], |a, b| p.pmul(&a, b));
    let (s, t) = p.bezout(&a, &b);
    let whole = |a: &P| -> Z { a.iter().map(|&c| Int::from(c)).collect() };
    let (mut g, mut h, mut s, mut t) = (whole(&a), whole(&b), whole(&s), whole(&t));
    // The exponents on the way to k: each is at most twice the one before.
    let mut steps = vec![k];
    while steps.last() != Some(&1) {
        steps.push(steps.last()?.div_ceil(2));
    }
    for (i, e) in steps.iter().rev().skip(1).enumerate() {
        let m = &Int::from(p.p).pow(*e as u64);
        let e = combined(f, &whole::mul(&g, &h)?, true, m);
        let (q, r) = divided(&whole::mul(&s, &e)?, &h, m)?;
        let te = combined(&whole::mul(&t, &e)?, &whole::mul(&q, &g)?, false, m);
        (g, h) = (combined(&g, &te, false, m), combined(&h, &r, false, m));
        if i + 2 < steps.len() {
            let sums = combined(&whole::mul(&s, &g)?, &whole::mul(&t, &h)?, false, m);
            let b = combined(&sums, &[Int::ONE], true, m);
            let (c, d) = divided(&whole::mul(&s, &b)?, &h, m)?;
            let tb = combined(&whole::mul(&t, &b)?, &whole::mul(&c, &g)?, false, m);
            (s, t) = (combined(&s, &d, true, m), combined(&t, &tb, true, m));
        }
    }
    lift(&g, left, p, k, pk, out)?;
    lift(&h, right, p, k, pk, out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn poly(a: &[i64]) -> Z {
        a.iter().map(|x| Int::from(*x)).collect()
    }
    /// Factors that Eisenstein's criterion proves irreducible, multiplied and found again.
    #[test]
    fn products_of_irreducible_factors() {
        let mut seed = 7u64;
        let mut next = |m: u64| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 33) % m
        };
        for round in 0..60 {
            let mut parts: Vec<Z> = (0..2 + round % 5)
                .map(|_| {
                    let (p, n) = ([2i64, 3, 5, 7][next(4) as usize], 1 + next(12) as usize);
                    let mut f = vec![p * (p * next(40) as i64 + 1) * if next(2) == 0 { 1 } else { -1 }];
                    f.extend((1..n).map(|_| p * (next(2001) as i64 - 1000)));
                    f.push(p * next(if round % 3 == 0 { 1 } else { 50 }) as i64 + 1);
                    whole::primitive(&poly(&f)).unwrap()
                })
                .collect();
            parts.sort();
            parts.dedup();
            let f = parts.iter().fold(poly(&[1]), |a, b| whole::mul(&a, b).unwrap());
            let (mut found, full) = factor_whole(&f);
            found.sort();
            assert_eq!((found, full), (parts, true), "round {round}");
        }
    }
    /// Irreducible ones that have only factors of low degree modulo every prime (Swinnerton-Dyer).
    #[test]
    fn many_factors_modulo_every_prime() {
        // from the squares of the roots: x^4 - 10 x^2 + 1, and with sqrt(5) also
        let f = poly(&[1, 0, -10, 0, 1]);
        let g = poly(&[576, 0, -960, 0, 352, 0, -40, 0, 1]);
        for h in [&f, &g] {
            assert_eq!(factor_whole(h), (vec![h.clone()], true));
        }
        let (mut fs, full) = factor_whole(&whole::mul(&f, &g).unwrap());
        fs.sort_by_key(Vec::len);
        assert_eq!((fs, full), (vec![f, g], true));
    }
}
