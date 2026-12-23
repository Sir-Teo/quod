//! Dense univariate polynomials modulo a word-sized prime.
use crate::Poly;
use quod_num::{work, Int};

pub type P = Vec<u64>;

pub fn trim(a: &mut P) {
    while a.last() == Some(&0) {
        a.pop();
    }
}
pub fn mulm(a: u64, b: u64, p: u64) -> u64 {
    (a as u128 * b as u128 % p as u128) as u64
}
pub fn powm(mut a: u64, mut e: u64, p: u64) -> u64 {
    let mut r = 1;
    while e > 0 {
        if e & 1 == 1 {
            r = mulm(r, a, p);
        }
        a = mulm(a, a, p);
        e >>= 1;
    }
    r
}
pub fn invm(a: u64, p: u64) -> u64 {
    powm(a, p - 2, p)
}
pub fn reduce_int(n: &Int, p: u64) -> u64 {
    n.div_floor(&Int::from(p)).1.to_u64().unwrap()
}
pub fn add(a: &P, b: &P, p: u64) -> P {
    let mut r: P = (0..a.len().max(b.len()))
        .map(|i| (a.get(i).unwrap_or(&0) + b.get(i).unwrap_or(&0)) % p)
        .collect();
    trim(&mut r);
    r
}
pub fn sub(a: &P, b: &P, p: u64) -> P {
    let mut r: P = (0..a.len().max(b.len()))
        .map(|i| (a.get(i).unwrap_or(&0) + p - b.get(i).unwrap_or(&0)) % p)
        .collect();
    trim(&mut r);
    r
}
pub fn mul(a: &P, b: &P, p: u64) -> P {
    if a.is_empty() || b.is_empty() {
        return vec![];
    }
    let mut r = vec![0u64; a.len() + b.len() - 1];
    for (i, &x) in a.iter().enumerate() {
        for (j, &y) in b.iter().enumerate() {
            r[i + j] = ((r[i + j] as u128 + x as u128 * y as u128) % p as u128) as u64;
        }
    }
    trim(&mut r);
    r
}
pub fn divrem(a: &P, b: &P, p: u64) -> (P, P) {
    let mut r = a.clone();
    if a.len() < b.len() {
        return (vec![], r);
    }
    let inv = invm(b[b.len() - 1], p);
    let mut q = vec![0; a.len() - b.len() + 1];
    for i in (0..q.len()).rev() {
        let c = mulm(r[i + b.len() - 1], inv, p);
        q[i] = c;
        if c != 0 {
            for (j, &y) in b.iter().enumerate() {
                r[i + j] = (r[i + j] + p - mulm(c, y, p)) % p;
            }
        }
    }
    trim(&mut q);
    trim(&mut r);
    (q, r)
}
pub fn monic(a: &P, p: u64) -> P {
    match a.last() {
        Some(&l) if l != 1 => {
            let i = invm(l, p);
            a.iter().map(|&x| mulm(x, i, p)).collect()
        }
        _ => a.clone(),
    }
}
pub fn gcd(a: &P, b: &P, p: u64) -> P {
    let (mut a, mut b) = (a.clone(), b.clone());
    while !b.is_empty() {
        let r = divrem(&a, &b, p).1;
        a = b;
        b = r;
    }
    monic(&a, p)
}
/// (s, t) with s*a + t*b = 1.
pub fn bezout(a: &P, b: &P, p: u64) -> (P, P) {
    let (mut r0, mut r1) = (a.clone(), b.clone());
    let (mut s0, mut s1, mut t0, mut t1): (P, P, P, P) = (vec![1], vec![], vec![], vec![1]);
    while !r1.is_empty() {
        let (q, r) = divrem(&r0, &r1, p);
        (r0, r1) = (r1, r);
        let s = sub(&s0, &mul(&q, &s1, p), p);
        (s0, s1) = (s1, s);
        let t = sub(&t0, &mul(&q, &t1, p), p);
        (t0, t1) = (t1, t);
    }
    let k = vec![invm(r0[0], p)];
    (mul(&s0, &k, p), mul(&t0, &k, p))
}
fn powmod(a: &P, e: &Int, f: &P, p: u64) -> P {
    let mut r = vec![1];
    for i in (0..e.bits()).rev() {
        if !work::spend(4 * (f.len() * f.len()) as u64) {
            break;
        }
        r = divrem(&mul(&r, &r, p), f, p).1;
        if e.bit(i) {
            r = divrem(&mul(&r, a, p), f, p).1;
        }
    }
    r
}
/// Irreducible monic factors of a monic squarefree polynomial (Cantor-Zassenhaus). Once the computation is stopped, the
/// factors are what was found until then.
pub fn factor(f: &P, p: u64) -> Vec<P> {
    let mut out = vec![];
    let mut f = f.clone();
    let x: P = vec![0, 1];
    let mut h = divrem(&x, &f, p).1;
    let mut d = 1;
    while f.len() > 2 * d && !work::stopped() {
        h = powmod(&h, &Int::from(p), &f, p);
        let g = gcd(&f, &sub(&h, &x, p), p);
        if g.len() > 1 {
            split(&g, d, p, &mut out);
            f = divrem(&f, &g, p).0;
            h = divrem(&h, &f, p).1;
        }
        d += 1;
    }
    if f.len() > 1 {
        out.push(monic(&f, p));
    }
    out
}
fn split(g: &P, d: usize, p: u64, out: &mut Vec<P>) {
    if g.len() - 1 == d {
        out.push(g.clone());
        return;
    }
    let e = (Int::from(p).pow(d as u64) - Int::ONE).shr(1);
    let mut seed = 0x9E3779B97F4A7C15u64 ^ (g.len() as u64);
    loop {
        if work::stopped() {
            return out.push(g.clone());
        }
        let r: P = (0..g.len() - 1)
            .map(|_| {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                seed % p
            })
            .collect();
        let mut r = r;
        trim(&mut r);
        if r.len() < 2 {
            continue;
        }
        let t = powmod(&r, &e, g, p);
        let h = gcd(g, &sub(&t, &vec![1], p), p);
        if h.len() > 1 && h.len() < g.len() {
            split(&h, d, p, out);
            split(&divrem(g, &h, p).0, d, p, out);
            return;
        }
    }
}
/// True only if a specialization proves gcd(a, b) has degree 0 in `v`.
pub fn coprime_image(a: &Poly, b: &Poly, v: usize) -> bool {
    const Q: u64 = 1_073_741_789;
    let point = |i: usize| powm(7, 1000 + 37 * i as u64, Q);
    let image = |f: &Poly| -> Option<P> {
        let mut out = vec![0u64; f.degree(v) as usize + 1];
        for (m, c) in f.terms() {
            let d = reduce_int(c.den(), Q);
            if d == 0 {
                return None;
            }
            let mut k = mulm(reduce_int(c.num(), Q), invm(d, Q), Q);
            for (i, &e) in m.iter().enumerate() {
                if i != v && e > 0 {
                    k = mulm(k, powm(point(i), e as u64, Q), Q);
                }
            }
            let e = *m.get(v).unwrap_or(&0) as usize;
            out[e] = (out[e] + k) % Q;
        }
        // The leading coefficient must survive for the degree bound to hold.
        if *out.last().unwrap() == 0 { None } else { Some(out) }
    };
    let (Some(mut x), Some(mut y)) = (image(a), image(b)) else { return false };
    while !y.is_empty() {
        // One step takes time with the product of the two lengths.
        if !quod_num::work::spend(4 * (x.len().saturating_sub(y.len()) + 1) as u64 * y.len() as u64) {
            return false;
        }
        let r = divrem(&x, &y, Q).1;
        (x, y) = (y, r);
    }
    x.len() == 1
}
