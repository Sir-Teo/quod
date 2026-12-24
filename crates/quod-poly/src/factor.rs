//! Factorization over the rationals: Yun squarefree decomposition, then Zassenhaus
//! (modular factorization, Hensel lifting, recombination). With several variables, one of
//! them is set to a large number, and the factors are read off the digits of theirs.
use crate::modp::{self, P};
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
        let (fs, full) = factor_z(&cs);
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
type Z = Vec<Int>;
fn zmul(a: &Z, b: &Z) -> Z {
    let mut r = vec![Int::ZERO; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            r[i + j] = &r[i + j] + &(x * y);
        }
    }
    r
}
/// Symmetric residues modulo m.
fn zmod(a: &Z, m: &Int) -> Z {
    let half = m.shr(1);
    let mut r: Z = a
        .iter()
        .map(|c| {
            let x = c.div_floor(m).1;
            if x > half { x - m } else { x }
        })
        .collect();
    while r.last().is_some_and(|c| c.is_zero()) {
        r.pop();
    }
    r
}
fn zprim(a: &Z) -> Z {
    let g = a.iter().fold(Int::ZERO, |g, c| g.gcd(c));
    let g = if a.last().unwrap().is_neg() { -g } else { g };
    a.iter().map(|c| c / &g).collect()
}
fn zdiv(a: &Z, b: &Z) -> Option<Z> {
    if a.len() < b.len() {
        return None;
    }
    let mut r = a.clone();
    let mut q = vec![Int::ZERO; a.len() - b.len() + 1];
    for i in (0..q.len()).rev() {
        let (c, m) = r[i + b.len() - 1].divrem(b.last().unwrap());
        if !m.is_zero() {
            return None;
        }
        for (j, y) in b.iter().enumerate() {
            r[i + j] = &r[i + j] - &(&c * y);
        }
        q[i] = c;
    }
    if r.iter().all(|c| c.is_zero()) { Some(q) } else { None }
}
fn to_p(a: &Z, p: u64) -> P {
    let mut r: P = a.iter().map(|c| modp::reduce_int(c, p)).collect();
    modp::trim(&mut r);
    r
}
/// The factors of x^n - 1 and x^n + 1: cyclotomic polynomials.
fn roots_of_unity(f: &Z) -> Option<Vec<Z>> {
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
    (&r * &r == d).then(|| [-&r, r].iter().map(|r| zprim(&vec![b + r, two.clone()])).collect())
}
/// Factor a primitive squarefree integer polynomial with positive leading coefficient.
fn factor_z(f: &Z) -> (Vec<Z>, bool) {
    let n = f.len() - 1;
    if n <= 1 {
        return (vec![f.clone()], true);
    }
    if let Some(fs) = roots_of_unity(f) {
        return (fs, true);
    }
    if let [c, b, a] = &f[..] {
        return (quadratic(a, b, c).unwrap_or_else(|| vec![f.clone()]), true);
    }
    let lc = f.last().unwrap().clone();
    let mut best: Option<(u64, Vec<P>)> = None;
    let mut p = Int::from(1i64 << 30);
    let mut tries = 0;
    loop {
        // A stopped computation knows nothing about the factors it has, nor that `f` is squarefree. If it is not, no
        // prime will do.
        if work::stopped() {
            return (vec![f.clone()], false);
        }
        if tries == 4 {
            break;
        }
        p = prime::next_prime(&p).expect("primes of one word are always found");
        let q = p.to_u64().unwrap();
        let g = to_p(f, q);
        if g.len() != f.len() {
            continue;
        }
        let dg: P = {
            let mut d: P = g.iter().enumerate().skip(1).map(|(i, &c)| modp::mulm(c, i as u64, q)).collect();
            modp::trim(&mut d);
            d
        };
        if modp::gcd(&g, &dg, q).len() != 1 {
            continue;
        }
        tries += 1;
        let Some(fs) = modp::factor(&modp::monic(&g, q), q) else { return (vec![f.clone()], false) };
        if fs.len() == 1 {
            return (vec![f.clone()], true);
        }
        if best.as_ref().is_none_or(|b| fs.len() < b.1.len()) {
            best = Some((q, fs));
        }
    }
    let (p, fs) = best.unwrap();
    // Mignotte: any factor has coefficients below 2^n * |f|_2; double it for signs, times lc.
    let norm = f.iter().fold(Int::ZERO, |a, c| a + c * c).root(2) + Int::ONE;
    let bound = (norm * lc.abs()).shl(n + 1);
    let (mut k, mut pk) = (1u32, Int::from(p));
    while pk <= bound {
        pk = pk * Int::from(p);
        k += 1;
    }
    let Some(mut lifted) = lift(f, fs, p, k, &pk) else { return (vec![f.clone()], false) };
    // Recombine modular factors into true ones, smallest subsets first.
    let (mut rest, mut out, mut size) = (f.clone(), vec![], 1);
    let (mut budget, mut full) = (400_000usize, true);
    while size * 2 <= lifted.len() {
        let mut found = None;
        for s in subsets(lifted.len(), size) {
            budget = budget.saturating_sub(1);
            if budget == 0 || !work::spend(8 + (size * pk.bits() / 32) as u64) {
                full = false;
                break;
            }
            let l = rest.last().unwrap().clone();
            // Cheap filter on the constant term.
            let c0 = s.iter().fold(l.clone(), |a, &i| (a * lifted[i].first().unwrap().clone()).div_floor(&pk).1);
            let c0 = zmod(&vec![c0], &pk).pop().unwrap_or(Int::ZERO);
            if c0.is_zero() || !(&l * &rest[0]).divrem(&c0).1.is_zero() {
                continue;
            }
            // Schoolbook products of numbers as long as `pk`.
            let words = pk.bits() as u64 / 64 + 1;
            if !work::spend((rest.len() * lifted.len()) as u64 * size as u64 * words * (words + 8)) {
                full = false;
                break;
            }
            let g = s.iter().fold(vec![l], |a, &i| zmod(&zmul(&a, &lifted[i]), &pk));
            let g = zprim(&g);
            if let Some(q) = zdiv(&rest, &g) {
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
    (out, full)
}
/// Hensel-lift f = lc * prod(fs) from modulo p to modulo p^k; returns monic factors, or `None` when the budget is gone.
fn lift(f: &Z, fs: Vec<P>, p: u64, k: u32, pk: &Int) -> Option<Vec<Z>> {
    let mut out = vec![];
    let mut target = zmod(f, pk);
    let pi = Int::from(p);
    for i in 0..fs.len() - 1 {
        let g0 = &fs[i];
        let lc = modp::reduce_int(target.last().unwrap(), p);
        let h0 = fs[i + 1..].iter().fold(vec![lc], |a, b| modp::mul(&a, b, p));
        let (s, t) = modp::bezout(g0, &h0, p);
        let int = |a: &P| -> Z { a.iter().map(|&c| Int::from(c)).collect() };
        let (mut g, mut h) = (int(g0), int(&h0));
        *h.last_mut().unwrap() = target.last().unwrap().clone();
        let mut q = pi.clone();
        for _ in 1..k {
            if !work::spend((g.len() * h.len()) as u64 * (4 + q.bits() as u64 / 32)) {
                return None;
            }
            let gh = zmul(&g, &h);
            let e: Z = (0..target.len().max(gh.len()))
                .map(|j| {
                    let a = target.get(j).cloned().unwrap_or(Int::ZERO);
                    let b = gh.get(j).cloned().unwrap_or(Int::ZERO);
                    (a - b).div_floor(pk).1 / &q
                })
                .collect();
            let e = to_p(&e, p);
            let (quo, dg) = modp::divrem(&modp::mul(&t, &e, p), g0, p);
            let dh = modp::add(&modp::mul(&s, &e, p), &modp::mul(&quo, &h0, p), p);
            for (j, c) in dg.iter().enumerate() {
                g[j] = &g[j] + &(&q * &Int::from(*c));
            }
            for (j, c) in dh.iter().enumerate() {
                if j < h.len() {
                    h[j] = &h[j] + &(&q * &Int::from(*c));
                }
            }
            q = q * &pi;
        }
        out.push(zmod(&g, pk));
        target = zmod(&h, pk);
    }
    // The last factor still carries the leading coefficient; make it monic modulo p^k.
    let inv = target.last().unwrap().xgcd(pk).1;
    out.push(zmod(&target.iter().map(|c| c * &inv).collect(), pk));
    Some(out)
}
